// Asks visitors which of the services from Settings → Tracking may count them, and loads only
// those. The notice itself is `resources/views/site/_consent.html`.

declare global {
    interface Window {
        _paq?: unknown[][];
        dataLayer?: unknown[];
    }
}

/** What a visitor decided, by service. A service that's missing hasn't been decided on. */
type Choices = Record<string, boolean>;

/** Where the browser keeps the decision. */
const KEY = 'consent';

/** The cookies the services leave behind, by how their names begin. */
const COOKIES = ['_ga', '_gid', '_gat', '_pk_', 'mtm_'];

function remembered(): Choices {
    try {
        const choices: unknown = JSON.parse(localStorage.getItem(KEY) ?? '{}');

        return choices && typeof choices === 'object' ? (choices as Choices) : {};
    } catch {
        return {};
    }
}

function remember(choices: Choices) {
    try {
        localStorage.setItem(KEY, JSON.stringify(choices));
    } catch {
        // A browser that keeps nothing asks again on the next page.
    }
}

function load(src: string, data: Record<string, string> = {}) {
    const script = document.createElement('script');

    script.src = src;
    script.async = true;
    Object.assign(script.dataset, data);
    document.head.append(script);
}

const loaders: Record<string, (service: HTMLInputElement) => void> = {
    matomo(service) {
        const { url = '', id = '' } = service.dataset;
        const queue = (window._paq ??= []);

        // Counting without having asked must leave nothing on the visitor's device.
        if (!('ask' in service.dataset)) {
            queue.push(['disableCookies']);
        }

        queue.push(['setTrackerUrl', `${url}matomo.php`], ['setSiteId', id], ['trackPageView'], ['enableLinkTracking']);
        load(`${url}matomo.js`);
    },
    fathom(service) {
        load('https://cdn.usefathom.com/script.js', { site: service.dataset.id ?? '' });
    },
    google_analytics(service) {
        const id = service.dataset.id ?? '';
        const queue = (window.dataLayer ??= []);

        // Google's script reads these entries only as the `arguments` of a function.
        function gtag(..._entry: unknown[]) {
            // eslint-disable-next-line prefer-rest-params
            queue.push(arguments);
        }

        gtag('js', new Date());
        gtag('config', id);
        load(`https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(id)}`);
    },
};

/** Deletes the services' cookies, wherever on the domain they were set. */
function forgetCookies() {
    const labels = location.hostname.split('.');
    const domains = ['', ...labels.map((_, index) => `; domain=.${labels.slice(index).join('.')}`)];

    for (const cookie of document.cookie.split('; ')) {
        const name = cookie.split('=')[0];

        if (COOKIES.some((start) => name.startsWith(start))) {
            for (const domain of domains) {
                document.cookie = `${name}=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/${domain}`;
            }
        }
    }
}

const notice = document.querySelector<HTMLElement>('[data-consent]');

if (notice) {
    const services = [...notice.querySelectorAll<HTMLInputElement>('[data-consent-service]')];
    const choices = notice.querySelector<HTMLElement>('[data-consent-choices]');
    const more = notice.querySelector<HTMLElement>('[data-consent-more]');
    const save = notice.querySelector<HTMLElement>('[data-consent-save]');
    const openers = document.querySelectorAll<HTMLElement>('[data-consent-open]');
    const running = new Set<string>();
    let opener: HTMLElement | null = null;

    const name = (service: HTMLInputElement) => service.dataset.consentService ?? '';
    const asks = (service: HTMLInputElement) => 'ask' in service.dataset;
    const allowed = (service: HTMLInputElement, decided: Choices) => decided[name(service)] ?? !asks(service);

    function showChoices(shown: boolean) {
        if (choices && more && save) {
            choices.hidden = !shown;
            save.hidden = !shown;
            more.hidden = shown;
            more.setAttribute('aria-expanded', String(shown));
        }
    }

    function open(withChoices: boolean) {
        const decided = remembered();

        // Nothing that waits for consent is ticked before a visitor ticks it.
        for (const service of services) {
            service.checked = allowed(service, decided);
        }

        showChoices(withChoices);
        notice!.hidden = false;
    }

    function run(decided: Choices) {
        for (const service of services) {
            if (allowed(service, decided) && !running.has(name(service))) {
                running.add(name(service));
                loaders[name(service)]?.(service);
            }
        }
    }

    function decide(decided: Choices) {
        remember(decided);
        notice!.hidden = true;
        opener?.focus();

        // A script that's running can't be taken back, so the page starts over without it.
        if (services.some((service) => running.has(name(service)) && !allowed(service, decided))) {
            forgetCookies();
            location.reload();

            return;
        }

        run(decided);
    }

    const all = (wanted: boolean) => Object.fromEntries(services.map((service) => [name(service), wanted]));

    notice.querySelector('[data-consent-accept]')?.addEventListener('click', () => decide(all(true)));
    notice.querySelector('[data-consent-reject]')?.addEventListener('click', () => decide(all(false)));
    more?.addEventListener('click', () => showChoices(true));
    save?.addEventListener('click', () =>
        decide(Object.fromEntries(services.map((service) => [name(service), service.checked]))),
    );

    for (const button of openers) {
        button.hidden = false;
        button.addEventListener('click', () => {
            opener = button;
            open(true);
            notice.focus();
        });
    }

    const decided = remembered();

    run(decided);

    if (services.some((service) => asks(service) && !(name(service) in decided))) {
        open(false);
    }
}

export {};
