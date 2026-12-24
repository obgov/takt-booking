use std::process::ExitCode;

// mimalloc выбран для мелких краткоживущих выделений памяти в потоках сервера.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    app::configure().run()
}
