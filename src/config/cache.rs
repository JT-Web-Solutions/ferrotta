use laravel::config::cache::Cache;
use laravel::config::{self, Env};

#[config::section]
fn cache(env: &Env) -> Cache {
    let mut cache = Cache::from_env(env);

    // Without a store of their own, every process would keep a cache of its own: pages the queue
    // worker warms, and what it tells the admin about it, would never reach the web server. Hosts
    // without a `.env`, such as Laravel Cloud, set no store at all.
    if env.get::<String>("CACHE_STORE").is_none() {
        cache.default = "database".to_owned();
    }

    cache
}
