// Copyright © SixtyFPS GmbH <info@slint.dev>
// SPDX-License-Identifier: GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0

//! Snapshotting a library whose component has `@children` inside a `PopupWindow`
//! used to leave the copy referring into the original loader's element tree.
//! Compiling an application against the copy then panicked (issue #15509).

use i_slint_compiler::CompilerConfiguration;
use i_slint_compiler::diagnostics::BuildDiagnostics;
use i_slint_compiler::generator::OutputFormat;
use i_slint_compiler::llr::lower_to_item_tree::lower_to_item_tree;
use i_slint_compiler::source_path::SourcePath;
use i_slint_compiler::typeloader::{TypeLoader, snapshot};

const KIT: &str = r#"
export component Menu {
    popup := PopupWindow { VerticalLayout { @children } }
    TouchArea { clicked => { popup.show(); } }
}
"#;

const HOST: &str = r#"
import { Menu } from "snapshot-popup-kit.slint";
export component Host inherits Window { Menu { Text { text: "x"; } } }
"#;

fn test_config() -> CompilerConfiguration {
    let mut config = CompilerConfiguration::new(OutputFormat::Interpreter);
    config.inline_all_elements = false;
    config.debug_info = true;
    config
}

fn load_kit(config: CompilerConfiguration) -> (TypeLoader, SourcePath) {
    let mut type_loader = TypeLoader::new(config, &mut BuildDiagnostics::default());
    let library_path = SourcePath::new("/tmp/snapshot-popup-kit.slint");
    let mut diag = BuildDiagnostics::default();
    i_slint_compiler::poll_ready(type_loader.load_file(
        &library_path,
        KIT.into(),
        false,
        &mut diag,
    ));
    assert!(!diag.has_errors(), "{:?}", diag.to_string_vec());
    (type_loader, library_path)
}

#[test]
fn compile_against_snapshot_copy_of_popup_with_children() {
    let (type_loader, _) = load_kit(test_config());
    let mut copy = snapshot(&type_loader).unwrap();
    drop(type_loader);

    let application_path = SourcePath::new("/tmp/snapshot-popup-host.slint");
    let mut diag = BuildDiagnostics::default();
    let _ = i_slint_compiler::poll_ready(copy.load_root_file(
        &application_path,
        HOST.into(),
        false,
        &mut diag,
    ));
    assert!(!diag.has_errors(), "{:?}", diag.to_string_vec());
}

#[test]
fn lower_snapshot_copy_of_popup_with_children_to_llr() {
    let config = test_config();
    let lowering_config = config.clone();
    let (type_loader, _) = load_kit(config);
    let mut copy = snapshot(&type_loader).unwrap();

    let application_path = SourcePath::new("/tmp/snapshot-popup-host.slint");
    let mut diag = BuildDiagnostics::default();
    let _ = i_slint_compiler::poll_ready(copy.load_root_file(
        &application_path,
        HOST.into(),
        false,
        &mut diag,
    ));
    assert!(!diag.has_errors(), "{:?}", diag.to_string_vec());
    lower_to_item_tree(copy.get_document(&application_path).unwrap(), &lowering_config);
}
