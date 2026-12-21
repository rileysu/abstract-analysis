cfg_select! {
    unix => { fn os() -> &'static str { "unix" } }
    _ => { fn os() -> &'static str { "other" } }
}
