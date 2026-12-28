use hbb_common::config::{Config, LocalConfig};

pub const APP_NAME: &str = "Suporte360BH";
pub const SERVER: &str = "suporte.360bh.cloud";
pub const SERVER_KEY: &str = include_str!("support_server.pub");

pub fn server_key() -> &'static str {
    let server = Config::get_rendezvous_server();
    if server == SERVER || server == format!("{SERVER}:21116") {
        SERVER_KEY.trim()
    } else {
        hbb_common::config::RS_PUB_KEY
    }
}

pub fn initialize() {
    if let Ok(mut name) = hbb_common::config::APP_NAME.write() {
        *name = APP_NAME.to_owned();
    }
    if let Ok(mut server) = hbb_common::config::PROD_RENDEZVOUS_SERVER.write() {
        if server.is_empty() {
            *server = SERVER.to_owned();
        }
    }
    if Config::get_option("approve-mode").is_empty() {
        Config::set_option("approve-mode".to_owned(), "click".to_owned());
    }
    if LocalConfig::get_option("lang").is_empty() {
        LocalConfig::set_option("lang".to_owned(), "pt-br".to_owned());
    }
}
