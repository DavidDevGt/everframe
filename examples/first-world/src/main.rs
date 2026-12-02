// SPDX-License-Identifier: MPL-2.0
//! Everframe — The First World: interactive demo and benchmark harness.
//!
//! `cli` parses arguments, `demo` is the windowed loop, `bench` the headless
//! runner, `scene` the world and its rendering, `overlay` the F1 diagnostics.
#![forbid(unsafe_code)]

#[cfg(feature = "alloc-stats")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

mod bench;
mod cli;
mod demo;
mod overlay;
mod scene;

fn main() {
    #[cfg(feature = "alloc-stats")]
    let _profiler = dhat::Profiler::builder().testing().build();

    let args = match cli::parse_args() {
        Ok(Some(args)) => args,
        Ok(None) => {
            print!("{}", cli::USAGE);
            return;
        }
        Err(e) => {
            eprintln!("error: {e}\n\n{}", cli::USAGE);
            std::process::exit(2);
        }
    };
    let result = if args.is_headless_run() {
        bench::run(&args.bench_config()).map(|report| print!("{report}"))
    } else {
        demo::run(&args)
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
