mod otel;
#[cfg(test)]
mod otel_test;

mod compression;
#[cfg(test)]
mod compression_test;

mod tls;
#[cfg(test)]
mod tls_test;

mod custom_error;
#[cfg(test)]
mod custom_error_test;

mod custom_error_with_msg;
#[cfg(test)]
mod custom_error_with_msg_test;

mod request_id;
#[cfg(test)]
mod request_id_test;

mod cors;
#[cfg(test)]
mod cors_test;

mod rate_limit;
#[cfg(test)]
mod rate_limit_test;
