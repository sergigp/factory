//! With the `web-ui` feature the front end's build is embedded in the
//! server: this says what to run when it is not there, instead of letting
//! the build fail on a folder it does not name.

use std::path::Path;

const DIST: &str = "../../apps/desktop/dist";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var_os("CARGO_FEATURE_WEB_UI").is_none() {
        return;
    }
    println!("cargo:rerun-if-changed={DIST}");
    if !Path::new(DIST).join("index.html").is_file() {
        panic!(
            "the `web-ui` feature embeds the front end's build, and apps/desktop/dist/index.html \
             is not there: run `npm ci && npm run build` in apps/desktop first"
        );
    }
}
