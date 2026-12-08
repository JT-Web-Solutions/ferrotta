// The script of your site's pages, loaded by `resources/views/site/layout.html`.
// It makes forms work without leaving the page and offers matches while a visitor types into the
// search. Add your own below.

import './consent';

/** Where a browser tab remembers that a form is under way, so a reload shows where it stands. */
const underWay = (handle: string) => `form:${handle}`;

/** The session's token, which the server wants back with everything that's sent. */
function token() {
    const cookie = document.cookie.split('; ').find((cookie) => cookie.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

/** What a form's fields of one name hold right now. */
function answers(form: Element, handle: string) {
    const fields = form.querySelectorAll<HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement>(
        `[name="data[${handle}]"], [name="data[${handle}][]"], [name="files[${handle}]"]`,
    );

    return [...fields]
        .filter(
            (field) =>
                !(field instanceof HTMLInputElement && ['checkbox', 'radio'].includes(field.type)) || field.checked,
        )
        .map((field) => field.value)
        .filter((value) => value !== '');
}

/** Shows the fields whose condition holds and hides the others, which then aren't sent. */
function applyConditions(form: Element) {
    for (const field of form.querySelectorAll<HTMLElement>('[data-show-if-field]')) {
        const given = answers(form, field.dataset.showIfField ?? '');
        const value = field.dataset.showIfValue ?? '';
        const shown = {
            equal: given.includes(value),
            different: !given.includes(value),
            filled: given.length > 0,
            empty: given.length === 0,
        }[field.dataset.showIfIs ?? ''];

        field.hidden = shown === false;

        for (const control of field.querySelectorAll<HTMLInputElement>('input, select, textarea')) {
            control.disabled = shown === false;
        }
    }
}

/** The scripts of CAPTCHA services that were asked for, so each one is loaded once. */
const captchaScripts = new Map<string, Promise<void>>();

type CaptchaApi = {
    render: (element: HTMLElement, options: { sitekey: string; callback: (token: string) => void }) => unknown;
    ready?: (run: () => void) => void;
};

/** Draws the challenge of a form that asks for one, and notes its answer for the server. */
function mountCaptcha(form: Element) {
    for (const place of form.querySelectorAll<HTMLElement>('[data-captcha]')) {
        const { captcha: name = '', captchaScript: source = '', sitekey = '' } = place.dataset;
        const answer = place.parentElement?.querySelector<HTMLInputElement>('[name=captcha]');

        if (!captchaScripts.has(source)) {
            captchaScripts.set(
                source,
                new Promise((resolve, reject) => {
                    const script = document.createElement('script');

                    script.src = source;
                    script.addEventListener('load', () => resolve());
                    script.addEventListener('error', reject);
                    document.head.append(script);
                }),
            );
        }

        captchaScripts
            .get(source)
            ?.then(() => {
                const api = (window as unknown as Record<string, CaptchaApi | undefined>)[name];
                const draw = () =>
                    api?.render(place, {
                        sitekey,
                        callback: (token) => {
                            if (answer) {
                                answer.value = token;
                            }
                        },
                    });

                // Only reCAPTCHA says when it's ready; the others are, once their script is loaded.
                if (name === 'grecaptcha' && api?.ready) {
                    api.ready(draw);
                } else {
                    draw();
                }
            })
            .catch(() => {});
    }
}

/** Puts what the server drew in the form's place. */
function replace(holder: Element, html: string) {
    const drawn = new DOMParser().parseFromString(html, 'text/html').querySelector<HTMLElement>('[data-form]');

    if (!drawn) {
        return;
    }

    if (drawn.dataset.formGo) {
        sessionStorage.removeItem(underWay(drawn.dataset.form ?? ''));
        window.location.assign(drawn.dataset.formGo);

        return;
    }

    holder.replaceWith(drawn);
    applyConditions(drawn);
    mountCaptcha(drawn);

    if ('formSent' in drawn.dataset) {
        sessionStorage.removeItem(underWay(drawn.dataset.form ?? ''));
    } else {
        sessionStorage.setItem(underWay(drawn.dataset.form ?? ''), '1');
    }

    drawn.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
    (
        drawn.querySelector<HTMLElement>('[data-form-focus]') ??
        drawn.querySelector<HTMLElement>('input:not([type=hidden]):not([tabindex="-1"]), select, textarea')
    )?.focus({
        preventScroll: true,
    });
}

document.addEventListener('submit', (event) => {
    const form = event.target;
    const holder = form instanceof HTMLFormElement ? form.closest('[data-form]') : null;

    if (!(form instanceof HTMLFormElement) || !holder) {
        return;
    }

    const goingBack = event.submitter instanceof HTMLButtonElement && event.submitter.name === 'back';

    // The browser points out what's missing, in the visitor's own language.
    if (!goingBack && !form.reportValidity()) {
        event.preventDefault();

        return;
    }

    event.preventDefault();

    const body = new FormData(form, event.submitter);

    for (const button of form.querySelectorAll('button')) {
        button.disabled = true;
    }

    fetch(form.action, { method: 'POST', body, headers: { 'X-Form': 'fragment', 'X-XSRF-TOKEN': token() } })
        .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
        .then((html) => replace(holder, html))
        // Whatever went wrong, the form's own page can take it from here.
        .catch(() => form.submit());
});

document.addEventListener('input', (event) => {
    const form = event.target instanceof Element ? event.target.closest('[data-form]') : null;

    if (form) {
        applyConditions(form);
    }
});

for (const holder of document.querySelectorAll<HTMLElement>('[data-form]')) {
    applyConditions(holder);
    mountCaptcha(holder);

    // A page from the cache shows every form at its start. A form that's under way is fetched as it stands.
    if (sessionStorage.getItem(underWay(holder.dataset.form ?? '')) && holder.dataset.formUrl) {
        fetch(`${holder.dataset.formUrl}&fragment=1`, { cache: 'no-store' })
            .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
            .then((html) => replace(holder, html))
            .catch(() => {});
    }
}

type Suggestion = { title: string; url: string; collection: string };

/** Offers the best matches below a search's field while a visitor types. */
function suggest(form: HTMLFormElement) {
    const field = form.querySelector<HTMLInputElement>('input[type=search]');
    const list = form.querySelector<HTMLElement>('[role=listbox]');
    const pattern = list?.querySelector('template');
    const address = form.dataset.searchSuggestions;

    if (!field || !list || !pattern || !address) {
        return;
    }

    let waiting: number | undefined;
    let latest = 0;
    let chosen = -1;

    const options = () => [...list.querySelectorAll<HTMLElement>('[role=option]')];
    const close = () => {
        list.hidden = true;
        chosen = -1;
        field.setAttribute('aria-expanded', 'false');
        field.removeAttribute('aria-activedescendant');
    };
    const choose = (index: number) => {
        const all = options();

        chosen = all.length === 0 ? -1 : (index + all.length) % all.length;

        for (const [position, option] of all.entries()) {
            option.setAttribute('aria-selected', String(position === chosen));
        }

        if (chosen >= 0) {
            field.setAttribute('aria-activedescendant', all[chosen].id);
        }
    };
    const show = (suggestions: Suggestion[]) => {
        for (const option of options()) {
            option.remove();
        }

        for (const [position, suggestion] of suggestions.entries()) {
            const option = pattern.content.cloneNode(true) as DocumentFragment;
            const item = option.querySelector<HTMLElement>('[role=option]');
            const link = option.querySelector('a');
            const title = option.querySelector('[data-suggestion-title]');
            const collection = option.querySelector('[data-suggestion-collection]');

            if (item) {
                item.id = `${list.id}-${position}`;
            }

            link?.setAttribute('href', suggestion.url);

            if (title) {
                title.textContent = suggestion.title;
            }

            if (collection) {
                collection.textContent = suggestion.collection;
            }

            list.append(option);
        }

        chosen = -1;
        list.hidden = suggestions.length === 0;
        field.setAttribute('aria-expanded', String(suggestions.length > 0));
        field.removeAttribute('aria-activedescendant');
    };

    field.addEventListener('input', () => {
        const terms = field.value.trim();
        const asked = ++latest;

        window.clearTimeout(waiting);

        if (terms.length < 2) {
            close();

            return;
        }

        waiting = window.setTimeout(() => {
            fetch(`${address}?q=${encodeURIComponent(terms)}`, { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : []))
                // An answer that arrives after a newer question is out of date.
                .then((suggestions: Suggestion[]) => asked === latest && show(suggestions))
                .catch(() => {});
        }, 200);
    });

    field.addEventListener('keydown', (event) => {
        if (list.hidden) {
            return;
        }

        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            choose(event.key === 'ArrowDown' ? chosen + 1 : Math.max(chosen, 0) - 1);
        } else if (event.key === 'Escape') {
            close();
        } else if (event.key === 'Enter' && chosen >= 0) {
            event.preventDefault();
            options()[chosen].querySelector('a')?.click();
        }
    });

    document.addEventListener('click', (event) => {
        if (!(event.target instanceof Node) || !form.contains(event.target)) {
            close();
        }
    });
}

for (const form of document.querySelectorAll<HTMLFormElement>('form[data-search-suggestions]')) {
    suggest(form);
}

/** Runs something once an element scrolls into view. */
function onceSeen(elements: Iterable<Element>, run: (element: HTMLElement) => void, share = 0.15) {
    const watcher = new IntersectionObserver(
        (seen) => {
            for (const entry of seen) {
                if (entry.isIntersecting) {
                    watcher.unobserve(entry.target);
                    run(entry.target as HTMLElement);
                }
            }
        },
        { threshold: share, rootMargin: '0px 0px -6% 0px' },
    );

    for (const element of elements) {
        watcher.observe(element);
    }
}

// What's marked with `data-reveal` rises into place when it's scrolled to.
onceSeen(document.querySelectorAll('[data-reveal]'), (element) => element.setAttribute('data-seen', ''));

// The header turns into glass once the page is scrolled, and opens its menu on small screens.
const header = document.querySelector<HTMLElement>('[data-header]');

function followScroll() {
    header?.toggleAttribute('data-scrolled', window.scrollY > 8);
}

window.addEventListener('scroll', followScroll, { passive: true });
followScroll();

const menuToggle = document.querySelector<HTMLButtonElement>('[data-menu-toggle]');

menuToggle?.addEventListener('click', () => {
    const open = header?.toggleAttribute('data-menu-open') ?? false;

    menuToggle.setAttribute('aria-expanded', String(open));
});

// A card's glow follows the pointer.
for (const card of document.querySelectorAll<HTMLElement>('[data-glow]')) {
    card.addEventListener('pointermove', (event) => {
        const box = card.getBoundingClientRect();

        card.style.setProperty('--mx', `${event.clientX - box.left}px`);
        card.style.setProperty('--my', `${event.clientY - box.top}px`);
    });
}
