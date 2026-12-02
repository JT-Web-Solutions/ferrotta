/** The CSRF token the server put in a cookie, which requests made with `fetch` have to send back themselves. */
function csrfToken() {
    const cookie = document.cookie.split('; ').find((part) => part.startsWith('XSRF-TOKEN='));

    return cookie ? decodeURIComponent(cookie.slice('XSRF-TOKEN='.length)) : '';
}

/** Headers for a `fetch` request to the admin that expects JSON back. */
export function jsonHeaders(): Record<string, string> {
    return { Accept: 'application/json', 'X-XSRF-TOKEN': csrfToken() };
}
