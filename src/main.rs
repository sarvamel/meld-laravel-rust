use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // Meld is a console and worker application. It registers no HTTP routes and serves no web
    // pages, so the binary always requires an explicit command.
    let mut arguments = std::env::args_os();
    let _program = arguments.next();
    match arguments.next() {
        None => {
            eprintln!("Meld is a console/worker application. Run a command, for example: meld list");
            ExitCode::FAILURE
        }
        Some(command) if command == "serve" => {
            eprintln!("Meld has no HTTP server. Run a console command instead, for example: meld list");
            ExitCode::FAILURE
        }
        Some(_) => app::configure().run(),
    }
}
