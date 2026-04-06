mod english;
mod french;
mod german;
mod hungarian;
mod spanish;

use zsozso_common::Language;
pub use zsozso_common::DbI18n;
use english::EnglishDb;
use french::FrenchDb;
use german::GermanDb;
use hungarian::HungarianDb;
use spanish::SpanishDb;

/// Factory function to get the appropriate DbI18n implementation
pub fn db_i18n(lang: Language) -> Box<dyn DbI18n> {
    match lang {
        Language::English => Box::new(EnglishDb),
        Language::French => Box::new(FrenchDb),
        Language::German => Box::new(GermanDb),
        Language::Hungarian => Box::new(HungarianDb),
        Language::Spanish => Box::new(SpanishDb),
        _ => Box::new(EnglishDb),
    }
}
