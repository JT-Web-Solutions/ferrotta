use laravel::model::model;
use laravel::time::Timestamp;

/// An address of a website that sends visitors on to another one.
#[model]
pub struct Redirection {
    pub id: i64,
    /// The handle of the website the address belongs to.
    pub site: String,
    /// The address inside the website, such as `/old`. One that ends in `/*` stands for
    /// everything below it.
    pub source: String,
    /// Where visitors are sent: an address inside the website, or a whole URL. A `*` stands for
    /// what the source's `*` stood for.
    pub target: String,
    /// `301` for an address that moved for good, `302` for one that's away for now.
    pub status: i32,
    /// Whether ferrotta made the redirect itself, when an entry's address changed.
    #[default]
    pub automatic: bool,
    /// How often visitors were sent on.
    #[default]
    pub hits: i64,
    pub last_hit_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
