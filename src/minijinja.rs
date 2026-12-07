//! The `diff_for_humans` filter for MiniJinja, the engine of Laravel Rust's views.
//!
//! ```
//! let mut env = minijinja::Environment::new();
//! owlfold_laravel_carbon::minijinja::register(&mut env);
//! env.add_template("t", "{{ created|diff_for_humans('ru') }}").unwrap();
//! let ten_minutes_ago = std::time::SystemTime::now()
//!     .duration_since(std::time::UNIX_EPOCH)
//!     .unwrap()
//!     .as_secs() as i64
//!     - 600;
//! let html = env
//!     .get_template("t")
//!     .unwrap()
//!     .render(minijinja::context! { created => ten_minutes_ago })
//!     .unwrap();
//! assert_eq!(html, "10 минут назад");
//! ```

use minijinja::{Environment, Error, ErrorKind};

/// Adds `value|diff_for_humans(locale)`: `value` in Unix seconds, relative to the current time;
/// an unknown locale reads in English.
pub fn register(env: &mut Environment<'_>) {
    env.add_filter("diff_for_humans", filter);
}

fn filter(value: i64, locale: Option<&str>) -> Result<String, Error> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| Error::new(ErrorKind::InvalidOperation, e.to_string()))?
        .as_secs();
    let now = i64::try_from(now).unwrap_or(i64::MAX);
    Ok(crate::diff_for_humans_or_english(
        locale.unwrap_or("en"),
        value,
        now,
    ))
}
