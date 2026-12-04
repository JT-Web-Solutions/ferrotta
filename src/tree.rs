//! A collection can arrange its entries as a tree of pages. A page's address then holds the
//! slugs of the pages above it, as in `/services/design`, and pages keep the order they were
//! given.

use std::collections::{HashMap, HashSet};

use crate::content::{Collection, HOME};
use crate::models::Entry;
use crate::redirects;

/// The entries of a collection on one website, in the order of the tree: every page is followed
/// by the pages below it.
pub async fn ordered(collection: &Collection, site: &str) -> laravel::Result<Vec<(Entry, usize)>> {
    let entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(site))
        .order_by(Entry::position.asc())
        .order_by(Entry::id.asc())
        .get()
        .await?;

    Ok(in_order(entries))
}

/// Puts entries in the order of the tree, each with how deep it is. An entry whose parent is
/// missing, or that would be below itself, moves to the top.
fn in_order(entries: Vec<Entry>) -> Vec<(Entry, usize)> {
    let ids: HashSet<i64> = entries.iter().map(|entry| entry.id).collect();
    let mut below: HashMap<Option<i64>, Vec<Entry>> = HashMap::new();

    for entry in entries {
        let parent = entry
            .parent_id
            .filter(|parent| ids.contains(parent) && *parent != entry.id);

        below.entry(parent).or_default().push(entry);
    }

    let mut ordered = Vec::new();
    let mut waiting: Vec<(Entry, usize)> = below
        .remove(&None)
        .unwrap_or_default()
        .into_iter()
        .rev()
        .map(|entry| (entry, 0))
        .collect();

    while let Some((entry, depth)) = waiting.pop() {
        let children = below.remove(&Some(entry.id)).unwrap_or_default();

        waiting.extend(children.into_iter().rev().map(|child| (child, depth + 1)));
        ordered.push((entry, depth));
    }

    // What's left is a circle of pages below each other, which no tree can hold.
    let mut lost: Vec<Entry> = below.into_values().flatten().collect();

    lost.sort_by_key(|entry| (entry.position, entry.id));
    ordered.extend(lost.into_iter().map(|entry| (entry, 0)));

    ordered
}

/// Brings the stored addresses of a collection's entries in line with the tree, and leaves a
/// redirect behind wherever a published page moved. `fresh` names entries that weren't live at
/// their old address, so nobody could have visited it.
pub async fn rebuild(collection: &Collection, site: &str, fresh: &[i64]) -> laravel::Result<()> {
    if !collection.tree {
        return Ok(());
    }

    let mut paths: Vec<String> = Vec::new();

    for (position, (mut entry, depth)) in ordered(collection, site).await?.into_iter().enumerate() {
        let position = position as i32;

        paths.truncate(depth);

        let path = match paths.last() {
            Some(above) => format!("{above}/{}", entry.slug),
            None => entry.slug.clone(),
        };

        paths.push(path.clone());

        // A page that lost its parent sits at the top from now on.
        let parent = if depth == 0 { None } else { entry.parent_id };

        if entry.path.as_deref() == Some(&path) && entry.parent_id == parent && entry.position == position {
            continue;
        }

        let old = collection.url_of(&entry);

        // The positions count through the whole tree, so sorting by them alone gives its order.
        entry
            .update()
            .path(Some(path))
            .parent_id(parent)
            .position(position)
            .await?;

        if entry.published
            && !fresh.contains(&entry.id)
            && let (Some(old), Some(new)) = (old, collection.url_of(&entry))
        {
            redirects::moved(&entry.site, &old, &new).await?;
        }
    }

    Ok(())
}

/// The published entries a website has at what a path holds after the collection's folder: a
/// slug, or in a tree the slugs from the top down to the page.
pub async fn published_at(collection: &Collection, site: &str, wanted: &str) -> laravel::Result<Vec<Entry>> {
    let entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(site))
        .filter(Entry::published.eq(true));

    match collection.tree {
        // An entry from before the collection became a tree has no stored address yet.
        true => {
            entries
                .filter(Entry::path.eq(wanted) | (Entry::path.is_null() & Entry::slug.eq(wanted)))
                .get()
                .await
        }
        false => entries.filter(Entry::slug.eq(wanted)).get().await,
    }
}

/// Keeps the addresses of a collection's pages working when its tree is switched on or off:
/// with a tree they follow it, without one every page goes back to the top.
pub async fn follow_setting(before: &Collection, after: &Collection) -> laravel::Result<()> {
    for website in crate::websites::Website::all().await? {
        if after.tree {
            rebuild(after, &website.handle, &[]).await?;
        } else if before.tree {
            for (mut entry, _) in ordered(before, &website.handle).await? {
                if entry.published
                    && let (Some(old), Some(new)) = (before.url_of(&entry), after.url_of(&entry))
                {
                    redirects::moved(&entry.site, &old, &new).await?;
                }

                // Without its stored address, a page counts as moved once the tree is back.
                entry.update().path(None::<String>).await?;
            }
        }
    }

    Ok(())
}

/// The pages above an entry, from the top of the tree down to its parent.
pub async fn ancestors(entry: &Entry) -> laravel::Result<Vec<Entry>> {
    let mut above = Vec::new();
    let mut next = entry.parent_id;

    while let Some(id) = next.filter(|id| *id != entry.id && above.iter().all(|other: &Entry| other.id != *id)) {
        let Some(parent) = Entry::query().filter(Entry::id.eq(id)).first().await? else {
            break;
        };

        next = parent.parent_id;
        above.push(parent);
    }

    above.reverse();

    Ok(above)
}

/// The published pages directly below an entry, in their order.
pub async fn children(entry: &Entry) -> laravel::Result<Vec<Entry>> {
    Entry::query()
        .filter(Entry::parent_id.eq(entry.id))
        .filter(Entry::collection.eq(&entry.collection))
        .filter(Entry::site.eq(&entry.site))
        .filter(Entry::published.eq(true))
        .order_by(Entry::position.asc())
        .order_by(Entry::id.asc())
        .get()
        .await
}

/// Whether an entry can have pages below it. The home page can't: its address is `/`, which
/// the pages at the top of the tree already start with.
pub fn takes_children(collection: &Collection, entry: &Entry) -> bool {
    !(collection.has_home() && entry.slug == HOME)
}

/// Puts a new entry at the end of the pages below its parent, or of those at the top.
pub async fn append(collection: &Collection, entry: &mut Entry) -> laravel::Result<()> {
    if !collection.tree {
        return Ok(());
    }

    entry.update().position(i32::MAX).await?;

    rebuild(collection, &entry.site, &[entry.id]).await
}

/// Lets the pages below a deleted entry move up to where it was.
pub async fn close_gap(collection: &Collection, deleted: &Entry) -> laravel::Result<()> {
    if !collection.tree {
        return Ok(());
    }

    for mut child in Entry::query().filter(Entry::parent_id.eq(deleted.id)).get().await? {
        child.update().parent_id(deleted.parent_id).await?;
    }

    rebuild(collection, &deleted.site, &[]).await
}

/// Arranges a collection's entries on one website as given: each entry with the page it's below,
/// in the order of the tree. Says nothing was done when the arrangement isn't a tree of exactly
/// these entries.
pub async fn arrange(collection: &Collection, site: &str, wanted: &[(i64, Option<i64>)]) -> laravel::Result<bool> {
    let entries = ordered(collection, site).await?;
    let known: HashMap<i64, &Entry> = entries.iter().map(|(entry, _)| (entry.id, entry)).collect();
    let mut placed: HashSet<i64> = HashSet::new();

    for (id, parent) in wanted {
        // A page comes after the page it's below, which also rules out circles.
        let fits = known.contains_key(id)
            && parent.is_none_or(|parent| {
                placed.contains(&parent)
                    && known
                        .get(&parent)
                        .is_some_and(|parent| takes_children(collection, parent))
            })
            && !(parent.is_some() && known.get(id).is_some_and(|entry| !takes_children(collection, entry)));

        if !fits || !placed.insert(*id) {
            return Ok(false);
        }
    }

    if placed.len() != known.len() {
        return Ok(false);
    }

    for (position, (id, parent)) in wanted.iter().enumerate() {
        let entry = known[id];
        let position = position as i32;

        if entry.parent_id != *parent || entry.position != position {
            entry.clone().update().parent_id(*parent).position(position).await?;
        }
    }

    rebuild(collection, site, &[]).await?;

    Ok(true)
}
