use laravel::prelude::*;
use laravel::url;
use laravel::view::View;
use serde_json::{Map, Value, json};

use crate::config::AuthSettings;

pub const LOGIN: &str = "/login";
pub const LOGOUT: &str = "/logout";
pub const REGISTER: &str = "/register";
pub const FORGOT: &str = "/password/reset";
pub const EMAIL: &str = "/password/email";
pub const RESET: &str = "/password/reset/{token}";
pub const UPDATE: &str = "/password/reset";
pub const CONFIRM: &str = "/password/confirm";
pub const VERIFY_NOTICE: &str = "/email/verify";
pub const VERIFY: &str = "/email/verify/{id}/{hash}";
pub const RESEND: &str = "/email/resend";

/// The Vue screen a handler shows, built like `RendersAuthComponent::authComponent`: the props the sidebar
/// expects (`action`, `csrf`, `errors`, `old`, `status` and the screen's own), without the `null` ones.
pub struct Screen {
    component: &'static str,
    props: Map<String, Value>,
    old: &'static [&'static str],
}

impl Screen {
    pub fn new(component: &'static str, action: &str) -> Self {
        let mut props = Map::new();
        props.insert("action".to_owned(), json!(url::to(action)));

        Self {
            component,
            props,
            old: &[],
        }
    }

    /// A prop; `None` leaves it out.
    pub fn prop(mut self, name: &str, value: Option<impl Into<Value>>) -> Self {
        if let Some(value) = value {
            self.props.insert(name.to_owned(), value.into());
        }

        self
    }

    /// A link to another screen, when that screen is on.
    pub fn link(self, name: &str, path: &str, enabled: bool) -> Self {
        self.prop(name, enabled.then(|| url::to(path)))
    }

    /// The fields whose old input comes back (never the passwords).
    pub fn old(mut self, fields: &'static [&'static str]) -> Self {
        self.old = fields;
        self
    }

    pub fn render(mut self, session: &Session, settings: &AuthSettings) -> View {
        let errors = session
            .get::<Value>("errors")
            .and_then(|forms| forms.get("default").cloned())
            .unwrap_or_else(|| json!({}));
        let old: Map<String, Value> = self
            .old
            .iter()
            .filter_map(|field| Some(((*field).to_owned(), session.old::<Value>(field)?)))
            .collect();

        self.props.insert("csrf".to_owned(), json!(session.token()));
        self.props.insert("errors".to_owned(), errors);
        self.props.insert("old".to_owned(), Value::Object(old));
        if let Some(status) = session.get::<String>("status") {
            self.props.insert("status".to_owned(), json!(status));
        }
        if let Some(tagline) = &settings.tagline {
            self.props.insert("tagline".to_owned(), json!(tagline));
        }

        view(
            "csgt_auth::component",
            data! { layout => settings.layout.clone(), component => self.component, props => Value::Object(self.props) },
        )
    }
}
