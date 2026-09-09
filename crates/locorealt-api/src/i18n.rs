//! Catalogue dump and locale cookie handlers.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use serenade_translation::{
    DEFAULT_LOCALE_COOKIE, Locale, LocaleNegotiator, MessageCatalogue, TomlCatalogueLoader,
    Translator, load_directory,
};

use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

/// Allowed UI domains for Angular shop and admin.
pub const DOMAIN_SHOP: &str = "shop";
pub const DOMAIN_ADMIN: &str = "admin";

/// Shared i18n state for the HTTP front.
#[derive(Clone)]
pub struct I18nState {
    /// Serenade translator (catalogues loaded at boot).
    pub translator: Arc<Translator>,
    /// Locale negotiator (`ru` / `fr`).
    pub negotiator: LocaleNegotiator,
    /// Locale tag → catalogue (for JSON dumps).
    catalogues: Arc<HashMap<String, MessageCatalogue>>,
}

impl I18nState {
    /// Loads catalogues from `translations_dir` and builds negotiator + dump map.
    ///
    /// # Errors
    ///
    /// Returns a string when catalogue load fails or a locale tag is invalid.
    pub fn load(translations_dir: &Path, translator: Arc<Translator>) -> Result<Self, String> {
        let loaders: [&dyn serenade_translation::CatalogueLoader; 1] = [&TomlCatalogueLoader];
        let loaded = if translations_dir.is_dir() {
            load_directory(translations_dir, &loaders).map_err(|err| err.to_string())?
        } else {
            HashMap::new()
        };
        let mut catalogues = HashMap::new();
        for (locale, catalogue) in loaded {
            catalogues.insert(locale.as_str().to_owned(), catalogue);
        }
        let default = Locale::new("ru").map_err(|err| err.to_string())?;
        let fr = Locale::new("fr").map_err(|err| err.to_string())?;
        let ru = Locale::new("ru").map_err(|err| err.to_string())?;
        let negotiator = LocaleNegotiator::new(default)
            .with_allowed(vec![ru, fr])
            .with_cookie_name(DEFAULT_LOCALE_COOKIE);
        Ok(Self {
            translator,
            negotiator,
            catalogues: Arc::new(catalogues),
        })
    }

    /// Messages for `locale` + `domain` (empty map when missing).
    #[must_use]
    pub fn messages_for(&self, locale: &str, domain: &str) -> HashMap<String, String> {
        self.catalogues
            .get(locale)
            .map(|catalogue| catalogue.all(domain))
            .unwrap_or_default()
    }
}

/// JSON body for `GET /v1/i18n/{locale}`.
#[derive(Debug, Serialize)]
pub struct CatalogueResponse {
    /// Locale tag.
    pub locale: String,
    /// Catalogue domain (`shop` or `admin`).
    pub domain: String,
    /// Id → template map.
    pub messages: HashMap<String, String>,
}

/// JSON body for `PUT /v1/i18n/locale`.
#[derive(Debug, Deserialize)]
pub struct SetLocaleBody {
    /// Requested locale tag (`ru` or `fr`).
    pub locale: String,
}

/// JSON echo after setting the locale cookie.
#[derive(Debug, Serialize)]
pub struct SetLocaleResponse {
    /// Effective locale tag.
    pub locale: String,
}

/// `GET /v1/i18n/{locale}?domain=shop|admin`.
#[must_use]
pub fn handle_catalogue_get(i18n: &I18nState, request: &Request, locale_raw: &str) -> Response {
    let Ok(locale) = Locale::new(locale_raw) else {
        return json_error(400, "invalid locale");
    };
    let matched = i18n
        .negotiator
        .allowed()
        .iter()
        .find(|item| item.language() == locale.language())
        .cloned();
    let Some(matched) = matched else {
        return json_error(400, "locale not allowed");
    };
    let domain = query_str(request, "domain").unwrap_or_else(|| DOMAIN_SHOP.to_owned());
    if domain != DOMAIN_SHOP && domain != DOMAIN_ADMIN {
        return json_error(400, "domain must be shop or admin");
    }
    let messages = i18n.messages_for(matched.as_str(), &domain);
    i18n.translator.set_locale(matched.clone());
    json_ok(
        200,
        &CatalogueResponse {
            locale: matched.as_str().to_owned(),
            domain,
            messages,
        },
    )
}

/// `PUT /v1/i18n/locale` with `{ "locale": "fr" }`.
#[must_use]
pub fn handle_locale_put(i18n: &I18nState, body: &[u8]) -> Response {
    let parsed: SetLocaleBody = match serde_json::from_slice(body) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid json"),
    };
    let Ok(locale) = Locale::new(&parsed.locale) else {
        return json_error(400, "invalid locale");
    };
    let matched = i18n
        .negotiator
        .allowed()
        .iter()
        .find(|item| item.language() == locale.language())
        .cloned()
        .unwrap_or_else(|| i18n.negotiator.default_locale().clone());
    i18n.translator.set_locale(matched.clone());
    let cookie = format!(
        "{DEFAULT_LOCALE_COOKIE}={tag}; Path=/; SameSite=Lax; Max-Age=31536000",
        tag = matched.as_str()
    );
    let mut response = json_ok(
        200,
        &SetLocaleResponse {
            locale: matched.as_str().to_owned(),
        },
    );
    response = response.with_header("set-cookie", cookie);
    response
}

fn query_str(request: &Request, key: &str) -> Option<String> {
    let query = request
        .query()
        .or_else(|| request.headers().get(QUERY_STRING_HEADER))
        .unwrap_or("");
    for pair in query.split('&').filter(|part| !part.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        let name = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        if name == key {
            return Some(percent_decode(value));
        }
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &input[i + 1..i + 3];
                if let Ok(value) = u8::from_str_radix(hex, 16) {
                    out.push(value);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serenade_translation::Translator;

    fn test_i18n() -> I18nState {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("repo root");
        let translations = root.join("translations");
        let mut translator = Translator::new(Locale::new("ru").expect("ru"))
            .with_fallbacks(vec![Locale::new("ru").expect("ru")]);
        translator
            .load_path(&translations)
            .expect("load translations");
        I18nState::load(&translations, Arc::new(translator)).expect("i18n")
    }

    #[test]
    fn catalogue_dump_shop_ru() {
        let i18n = test_i18n();
        let mut request = Request::new(serenade_http::Method::Get, "/v1/i18n/ru");
        request = request.with_query("domain=shop");
        let resp = handle_catalogue_get(&i18n, &request, "ru");
        assert_eq!(resp.status(), 200);
        let body = resp.body_str().expect("body");
        assert!(body.contains("\"brand\""));
        assert!(body.contains("LocoRealt"));
        assert!(body.contains("\"domain\":\"shop\""));
    }

    #[test]
    fn set_locale_sets_cookie() {
        let i18n = test_i18n();
        let resp = handle_locale_put(&i18n, br#"{"locale":"fr"}"#);
        assert_eq!(resp.status(), 200);
        let cookie = resp.headers().get("set-cookie").expect("cookie");
        assert!(cookie.contains("_locale=fr"));
    }
}
