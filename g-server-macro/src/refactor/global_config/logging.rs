use quote::ToTokens;
use syn::parse::{Parse, ParseStream};

use crate::refactor::types::{bool_expr::BoolExpr, str_expr::StrExpr};

mod log_level;
#[cfg(test)]
mod log_level_test;

mod log_format;
#[cfg(test)]
mod log_format_test;

mod log_output;
#[cfg(test)]
mod log_output_test;

mod log_time_offset;
#[cfg(test)]
mod log_time_offset_test;

mod logger_init;
#[cfg(test)]
mod logger_init_test;

pub(crate) struct Logging {
    pub enable: Option<BoolExpr>,
    /// Max log level.
    ///
    /// All levels above this won't be logged.
    pub level: Option<log_level::LogLevel>,
    /// Logging format: default(normal oneline log), pretty(multiline), json.
    pub format: Option<log_format::LogFormat>,
    /// Timestamp offset: utc(0) or local
    pub time_offset: Option<log_time_offset::LogTimeOffset>,
    /// Set logs target: stdout, stderr, or directly to file
    pub target: Option<log_output::LogOutput>,

    /// `init()` function to initializes the logger
    pub init_fn: Option<logger_init::LogInitFn>,
    // pub otel: Option<OTelLogging>,
}
