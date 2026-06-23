use super::{derive_http_origin_from_ws_url, ChannelState};

#[test]
fn oss_default_state_uses_nebutra_production_endpoints() {
    let state = ChannelState::init();

    assert_eq!(
        state.config.server_config.server_root_url,
        "https://app.nebutra.com"
    );
    assert_eq!(
        state.config.server_config.rtc_server_url,
        "wss://rtc.app.nebutra.com/graphql/v2"
    );
    assert_eq!(
        state
            .config
            .server_config
            .session_sharing_server_url
            .as_deref(),
        Some("wss://sessions.app.nebutra.com"),
    );
    assert_eq!(
        state.config.oz_config.oz_root_url,
        "https://app.nebutra.com"
    );
    assert_eq!(
        state.config.oz_config.workload_audience_url.as_deref(),
        Some("https://app.nebutra.com"),
    );
}

#[test]
fn wss_becomes_https_and_strips_path() {
    let got = derive_http_origin_from_ws_url("wss://rtc.app.nebutra.com/graphql/v2");
    assert_eq!(got.as_deref(), Some("https://rtc.app.nebutra.com"));
}

#[test]
fn ws_becomes_http_and_preserves_port() {
    let got = derive_http_origin_from_ws_url("ws://localhost:8080/graphql/v2");
    assert_eq!(got.as_deref(), Some("http://localhost:8080"));
}

#[test]
fn unparseable_input_returns_none() {
    assert!(derive_http_origin_from_ws_url("not a url").is_none());
    assert!(derive_http_origin_from_ws_url("https://app.nebutra.com").is_none());
}
