// The script of your site's pages, loaded by `resources/views/site/layout.html`.
// It makes forms work without leaving the page. Add your own below.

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
        `[name="data[${handle}]"], [name="data[${handle}][]"]`,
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

    // A page from the cache shows every form at its start. A form that's under way is fetched as it stands.
    if (sessionStorage.getItem(underWay(holder.dataset.form ?? '')) && holder.dataset.formUrl) {
        fetch(`${holder.dataset.formUrl}&fragment=1`, { cache: 'no-store' })
            .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
            .then((html) => replace(holder, html))
            .catch(() => {});
    }
}

export {};
