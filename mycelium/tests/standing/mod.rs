//! What a machine declares of itself to the node a test starts under
//! a home of its own, which is what gives it its standing there.

use std::fs;
use std::path::Path;

use serde_json::json;

/// Declares the machine of the node under `home` a worker: one paid
/// for, which reaches no network, outlives nothing and bears no taint.
pub fn a_worker(home: &Path) {
    let config = home.join("c").join("mycelium");
    fs::create_dir_all(&config).expect("its configuration's folder is made");
    let fence = json!({"builders": [], "forges": [], "secrets": []});
    let declared = json!({
        "reach": [], "outlives": [], "costs_money": true, "taints": [],
        "fence": {"none": fence, "fence": fence, "strict": fence},
    });
    fs::write(config.join("declared.json"), declared.to_string())
        .expect("what it declares is written");
}
