// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use substrate_build_script_utils::{generate_cargo_keys, rerun_if_git_head_changed};

fn main() {
    generate_cargo_keys();

    rerun_if_git_head_changed();
}
