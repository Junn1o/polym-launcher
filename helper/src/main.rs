fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(polym_helper::exit_code(&polym_helper::run(&args)));
}
