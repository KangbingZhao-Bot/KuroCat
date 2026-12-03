#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(command @ ("show" | "hide")) = args.get(1).map(String::as_str) {
        if args.len() != 2 {
            eprintln!("Usage: KuroCat show|hide");
            std::process::exit(2);
        }
        #[cfg(unix)]
        let result = kuro_cat_pet_lib::run_visibility_cli(command == "show");
        #[cfg(not(unix))]
        let result: Result<(), String> =
            Err(format!("{command} is available on macOS and Linux only."));
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }
    if args.iter().any(|a| a == "--mcp") {
        kuro_cat_pet_lib::run_mcp_stdio();
        return;
    }
    if args.iter().any(|a| a == "--hook") {
        kuro_cat_pet_lib::run_hook_cli(&args);
        return;
    }
    if let Some(action) = kuro_cat_pet_lib::parse_admin_autostart_cli_action(&args) {
        let code = kuro_cat_pet_lib::run_admin_autostart_cli(action);
        std::process::exit(code);
    }
    kuro_cat_pet_lib::run();
}
