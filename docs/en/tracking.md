# Tracking and consent

ferrotta can count the visitors of your site with Matomo, Fathom Analytics, or Google Analytics. As soon as one of them is set up, your pages ask visitors for their consent, load the service only for those who agree, and let everyone change their mind later. This page explains how to set up a service, what visitors see, and when nothing is asked at all.

> [!NOTE]
> The **Tracking** section is part of **Settings**, which is open to administrators and to roles with the right **Settings**; see [Roles](users.md#roles).

## Set up a service

1. Open **Settings** in the sidebar and select **Tracking**.
2. Fill in the fields of the service you use:

    | Service | What to enter |
    | --- | --- |
    | **Matomo** | **Address of Matomo**, such as `https://stats.example.com`, and the **Site ID**, the number your site has in Matomo |
    | **Fathom Analytics** | The **Site ID** from Fathom, made of letters and digits |
    | **Google Analytics** | The **Measurement ID** of a Google Analytics 4 property, which starts with `G-` |

3. Select **Save**.

You can use several services at once. To stop using a service, empty its fields and save.

Saving empties the [page cache](settings.md#page-cache), so every page shows the change at once.

The services are the same for all of your [websites](websites.md). Pages shown as a [preview](entries.md#preview-an-entry-before-its-published) in the admin never load a service.

## What visitors see

While at least one service is set up, every page of your site shows a notice named **Privacy settings** at the bottom of the screen to visitors who haven't decided yet. It offers three choices:

- **Accept all** loads every service.
- **Reject all** loads none.
- **Choose** lists the services with a box for each, and **Save choice** keeps what is ticked. No box is ticked before the visitor ticks it.

**Accept all** and **Reject all** look the same, so neither is the easier choice.

A service is loaded only after the visitor agreed to it. Before that, the page loads nothing from the service and the service sets no cookies.

The decision is kept in the visitor's browser and holds for every page of the site. When you add another service later, visitors are asked again, about that service.

### Change or withdraw consent

The bottom of every page has a link named **Privacy settings**. It opens the notice again with the boxes as the visitor left them. When a visitor withdraws consent for a service that is already running, the page deletes the service's cookies and loads again without it.

### Link your privacy policy

Under **Consent** in the **Tracking** section, enter where your privacy policy is, either as a page of your site such as `/privacy` or as a full address. The notice then links to it. With several websites, each has a field of its own.

ferrotta doesn't write the privacy policy for you. Name the services you use in it.

## Count without asking first

Matomo and Fathom Analytics have a switch named **Count without asking first**. With it on:

- The service counts every visitor right away, and the notice doesn't appear for it.
- Matomo is told to set no cookies.
- Visitors can still object: **Privacy settings** at the bottom of every page lists the service with its box ticked, and unticking it stops the counting.

> [!IMPORTANT]
> Whether you may count without consent depends on the law that applies to you and on how the service is set up. Check with whoever advises you on data protection before you turn this on.

Google Analytics has no such switch. It sets cookies and sends data to Google, so it always waits for consent.

## When nothing is asked

Without a service, your pages show no notice and no **Privacy settings** link. The cookies ferrotta itself sets are needed to run the site: they keep a form's protection against forged requests working and remember who is signed in to the admin. Cookies of this kind need no consent, only a mention in your privacy policy.

## In your own layout

The notice is the template `resources/views/site/_consent.html`, which `layout.html` includes right before `</body>`:

```jinja
{% include "site._consent" %}
```

Keep this line when you write a layout of your own, or no service is ever loaded. The link that opens the notice again is any button with the attribute `data-consent-open`:

```jinja
{% if trackers() and not preview %}
    <button type="button" data-consent-open hidden>{{ trans("site.consent.title", site.locale) }}</button>
{% endif %}
```

`trackers()` lists the services that are set up, and `privacy_url(site.handle)` gives the address of the website's privacy policy. The script that shows the notice and loads the services is `resources/js/consent.ts`.

## What isn't possible yet

- Other services, such as a tag manager or advertising scripts. Add those to your layout yourself; the notice doesn't cover them.
- Different services or IDs for each website.
- Changing the texts of the notice in the admin. They are in `resources/lang`.
- A record of the consents visitors gave. The decision is kept only in each visitor's browser.
- Asking before a video from YouTube or Vimeo is shown.
