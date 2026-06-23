#[test]
fn core_runtime_copy_does_not_expose_upstream_warp_branding() {
    let checked_sources = [
        (
            "workspace/view.rs",
            include_str!("workspace/view.rs"),
            &[
                "Update Warp",
                "Warp updated!",
                "Warp Essentials",
                "Command from Warp AI",
                "Ask Warp AI",
                "Plan synced to your Warp Drive",
                "\"View Warp logs\"",
            ][..],
        ),
        (
            "workspace/mod.rs",
            include_str!("workspace/mod.rs"),
            &["Quit Warp", "Toggle Warp AI", "View Warp logs"][..],
        ),
        (
            "workspace/view/left_panel.rs",
            include_str!("workspace/view/left_panel.rs"),
            &["tooltip_text: \"Warp Drive\""][..],
        ),
        (
            "ai_assistant/mod.rs",
            include_str!("ai_assistant/mod.rs"),
            &["\"Warp AI\"", "\"Ask Warp AI\""][..],
        ),
        (
            "ai_assistant/panel.rs",
            include_str!("ai_assistant/panel.rs"),
            &[
                "ask Warp AI",
                "Close Warp AI",
                "Restart Warp AI",
                "Warp AI Transcript",
                "Warp AI: {}",
            ][..],
        ),
        (
            "search/command_search/warp_ai.rs",
            include_str!("search/command_search/warp_ai.rs"),
            &["Ask Warp AI", "using Warp AI", "Warp AI:"][..],
        ),
        (
            "quit_warning/mod.rs",
            include_str!("quit_warning/mod.rs"),
            &["Quit Warp?"][..],
        ),
    ];

    for (source, contents, forbidden_terms) in checked_sources {
        for forbidden in forbidden_terms {
            assert!(
                !contents.contains(forbidden),
                "{source} still exposes upstream branding: {forbidden}"
            );
        }
    }
}

#[test]
fn secondary_product_surfaces_do_not_expose_upstream_warp_branding() {
    let checked_sources = [
        (
            "resource_center/sections.rs",
            include_str!("resource_center/sections.rs"),
            &[
                "Access all of Warp",
                "Make Warp your own",
                "Set up Warp",
                "Integrate Warp",
                "How Warp uses Warp",
                "Warp's engineering team",
            ][..],
        ),
        (
            "reward_view.rs",
            include_str!("reward_view.rs"),
            &[
                "Warp theme",
                "referring someone to Warp",
                "being referred to Warp",
            ][..],
        ),
        (
            "settings/import/view.rs",
            include_str!("settings/import/view.rs"),
            &["Reset to Warp defaults"][..],
        ),
        (
            "prompt/editor_modal.rs",
            include_str!("prompt/editor_modal.rs"),
            &["Warp terminal prompt"][..],
        ),
        (
            "ai_assistant/transcript.rs",
            include_str!("ai_assistant/transcript.rs"),
            &["Warp AI might forget"][..],
        ),
    ];

    for (source, contents, forbidden_terms) in checked_sources {
        for forbidden in forbidden_terms {
            assert!(
                !contents.contains(forbidden),
                "{source} still exposes upstream branding: {forbidden}"
            );
        }
    }
}

#[test]
fn agent_drive_and_toast_surfaces_do_not_expose_upstream_warp_branding() {
    let checked_sources = [
        (
            "drive/index.rs",
            include_str!("drive/index.rs"),
            &[
                "const WARP_DRIVE_TITLE: &str = \"Warp Drive\"",
                "already on Warp",
                "Syncing Warp Drive",
                "Text::new_inline(\"Warp Drive\"",
            ][..],
        ),
        (
            "drive/workflows/modal.rs",
            include_str!("drive/workflows/modal.rs"),
            &["with Warp AI"][..],
        ),
        (
            "terminal/view/use_agent_footer/mod.rs",
            include_str!("terminal/view/use_agent_footer/mod.rs"),
            &["Ask the Warp agent"][..],
        ),
        (
            "ai/agent_tips.rs",
            include_str!("ai/agent_tips.rs"),
            &[
                "access Warp actions",
                "Warp Drive objects",
                "Warpify a remote SSH session",
                "Some(\"Warp Drive.\"",
            ][..],
        ),
        (
            "ai/blocklist/telemetry_banner.rs",
            include_str!("ai/blocklist/telemetry_banner.rs"),
            &["Help improve Warp", "improve Warp's AI capabilities"][..],
        ),
        (
            "ai/blocklist/code_block.rs",
            include_str!("ai/blocklist/code_block.rs"),
            &["Open in Warp"][..],
        ),
        (
            "workspace/view.rs",
            include_str!("workspace/view.rs"),
            &[
                "Warp doesn't have permission",
                "restart Warp if this keeps happening",
                "Warp is unable to perform the update",
                "Have Warp installed",
            ][..],
        ),
        (
            "ai/execution_profiles/editor/ui_helpers.rs",
            include_str!("ai/execution_profiles/editor/ui_helpers.rs"),
            &["Warp may automatically switch", "synced to Warp Drive"][..],
        ),
    ];

    for (source, contents, forbidden_terms) in checked_sources {
        for forbidden in forbidden_terms {
            assert!(
                !contents.contains(forbidden),
                "{source} still exposes upstream branding: {forbidden}"
            );
        }
    }
}

#[test]
fn oauth_ambient_agent_and_plugin_surfaces_do_not_expose_upstream_warp_branding() {
    let checked_sources = [
        (
            "ai/mcp/templatable_manager/oauth.rs",
            include_str!("ai/mcp/templatable_manager/oauth.rs"),
            &["Some(\"Warp\")"][..],
        ),
        (
            "ai/harness_availability.rs",
            include_str!("ai/harness_availability.rs"),
            &["display_name: \"Warp\""][..],
        ),
        (
            "terminal/view/ambient_agent/host_selector.rs",
            include_str!("terminal/view/ambient_agent/host_selector.rs"),
            &["Host::Warp => \"Warp\""][..],
        ),
        (
            "terminal/view/ambient_agent/tips.rs",
            include_str!("terminal/view/ambient_agent/tips.rs"),
            &["into Warp to continue", "opening the Warp terminal"][..],
        ),
        (
            "terminal/view/ambient_agent/harness_selector.rs",
            include_str!("terminal/view/ambient_agent/harness_selector.rs"),
            &["Warp Agent", "use Warp"][..],
        ),
        (
            "terminal/view/ambient_agent/auth_secret_ftux_view.rs",
            include_str!("terminal/view/ambient_agent/auth_secret_ftux_view.rs"),
            &["in Warp."][..],
        ),
        (
            "ai/agent_management/cloud_setup_guide_view.rs",
            include_str!("ai/agent_management/cloud_setup_guide_view.rs"),
            &[
                "directly in Warp",
                "Warp's environment setup",
                "Warp's Agent tasks",
                "@Warp",
            ][..],
        ),
        (
            "ai/blocklist/agent_view/agent_input_footer/mod.rs",
            include_str!("ai/blocklist/agent_view/agent_input_footer/mod.rs"),
            &["Warp plugin", "within Warp"][..],
        ),
    ];

    for (source, contents, forbidden_terms) in checked_sources {
        for forbidden in forbidden_terms {
            assert!(
                !contents.contains(forbidden),
                "{source} still exposes upstream branding: {forbidden}"
            );
        }
    }
}

#[test]
fn high_visibility_product_copy_uses_foundry_branding() {
    let checked_sources = [
        (
            "settings_view/appearance_page.rs",
            include_str!("settings_view/appearance_page.rs"),
            &["Warp mode"][..],
        ),
        (
            "ai/mcp/templatable_manager/oauth.rs",
            include_str!("ai/mcp/templatable_manager/oauth.rs"),
            &["Warp desktop app first"][..],
        ),
        (
            "env_vars/view/env_var_collection.rs",
            include_str!("env_vars/view/env_var_collection.rs"),
            &["Warp never stores external secrets"][..],
        ),
        (
            "ai/ai_document_view.rs",
            include_str!("ai/ai_document_view.rs"),
            &["your Warp Drive", "Show in Warp Drive"][..],
        ),
        (
            "terminal/input.rs",
            include_str!("terminal/input.rs"),
            &["Warp anything e.g.", "Show Warp network log"][..],
        ),
        (
            "workspace/cli_install.rs",
            include_str!("workspace/cli_install.rs"),
            &["Warp needs administrator privileges"][..],
        ),
        (
            "terminal/view/init.rs",
            include_str!("terminal/view/init.rs"),
            &["Ask Warp AI"][..],
        ),
        (
            "terminal/view/use_agent_footer/warpify_footer.rs",
            include_str!("terminal/view/use_agent_footer/warpify_footer.rs"),
            &[
                "Warpify subshell",
                "Warpify SSH session",
                "Enable Warp shell integration",
                "Ask the Warp agent",
            ][..],
        ),
        (
            "terminal/cli_agent_sessions/plugin_manager/codex.rs",
            include_str!("terminal/cli_agent_sessions/plugin_manager/codex.rs"),
            &["Warp Notifications", "Warp can display"][..],
        ),
        (
            "terminal/cli_agent_sessions/plugin_manager/mod.rs",
            include_str!("terminal/cli_agent_sessions/plugin_manager/mod.rs"),
            &["Warp plugin installed", "Warp plugin updated"][..],
        ),
        (
            "terminal/cli_agent_sessions/plugin_manager/opencode.rs",
            include_str!("terminal/cli_agent_sessions/plugin_manager/opencode.rs"),
            &["Warp Plugin", "Warp plugin"][..],
        ),
        (
            "terminal/cli_agent_sessions/plugin_manager/claude.rs",
            include_str!("terminal/cli_agent_sessions/plugin_manager/claude.rs"),
            &["Warp Plugin", "Warp plugin"][..],
        ),
        (
            "terminal/cli_agent_sessions/plugin_manager/gemini.rs",
            include_str!("terminal/cli_agent_sessions/plugin_manager/gemini.rs"),
            &["Warp Plugin", "Warp plugin", "Warp extension"][..],
        ),
    ];

    for (source, contents, forbidden_terms) in checked_sources {
        for forbidden in forbidden_terms {
            assert!(
                !contents.contains(forbidden),
                "{source} still exposes high-visibility upstream branding: {forbidden}"
            );
        }
    }
}

#[test]
fn oss_app_packaging_uses_foundry_executable_name() {
    let checked_sources = [
        (
            "app/Cargo.toml",
            include_str!("../Cargo.toml"),
            &[
                "default-run = \"warp-oss\"",
                "name = \"warp-oss\"",
                "[package.metadata.bundle.bin.warp-oss]",
            ][..],
        ),
        (
            "app/src/bin/oss.rs",
            include_str!("bin/oss.rs"),
            &["<string>warp-oss</string>"][..],
        ),
        (
            "script/run",
            include_str!("../../script/run"),
            &["WARP_BIN_NAME=\"warp-oss\""][..],
        ),
        (
            "script/macos/run",
            include_str!("../../script/macos/run"),
            &["or \"warp-oss\"", "warp-oss.log"][..],
        ),
        (
            "script/macos/bundle",
            include_str!("../../script/macos/bundle"),
            &["WARP_BIN=\"warp-oss\"", "bin/warp-oss"][..],
        ),
        (
            "script/linux/bundle",
            include_str!("../../script/linux/bundle"),
            &["WARP_BIN=\"warp-oss\""][..],
        ),
        (
            "script/wasm/bundle",
            include_str!("../../script/wasm/bundle"),
            &["WARP_BIN=\"warp-oss\""][..],
        ),
        (
            "script/windows/bundle.ps1",
            include_str!("../../script/windows/bundle.ps1"),
            &["$WARP_BIN = 'warp-oss'"][..],
        ),
        (
            "script/windows/windows-installer.iss",
            include_str!("../../script/windows/windows-installer.iss"),
            &["warp-oss.cmd"][..],
        ),
        (
            "app/src/autoupdate/mac.rs",
            include_str!("autoupdate/mac.rs"),
            &["Channel::Oss => \"warp-oss\""][..],
        ),
        (
            "app/src/autoupdate/linux.rs",
            include_str!("autoupdate/linux.rs"),
            &["Channel::Oss => \"warp-oss\""][..],
        ),
        (
            "app/src/autoupdate/windows.rs",
            include_str!("autoupdate/windows.rs"),
            &["Channel::Oss => \"warp-oss\""][..],
        ),
    ];

    for (source, contents, forbidden_terms) in checked_sources {
        for forbidden in forbidden_terms {
            assert!(
                !contents.contains(forbidden),
                "{source} still uses the upstream OSS executable name: {forbidden}"
            );
        }
    }

    let app_manifest = include_str!("../Cargo.toml");
    assert!(app_manifest.contains("default-run = \"foundry-oss\""));
    assert!(app_manifest.contains("name = \"foundry-oss\""));
    assert!(app_manifest.contains("[package.metadata.bundle.bin.foundry-oss]"));
}
