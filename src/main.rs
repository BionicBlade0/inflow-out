// mod graph;
mod network;
mod node;
mod tests;
mod utdf;

use crate::utdf::{AsLowercase, Utdf};
use clap::Parser;
use std::{fs, path, time};

// const NETWORK_CSV_READ_PATH: &str = "C:/synchro_balancer/resource/testcase/synchro_layout.csv";
// const BALANCED_NETWORK_CSV_WRITE_PATH: &str =
//     "C:/synchro_balancer/resource/testcase/balanced_vol.csv";

// const NETWORK_CSV_READ_PATH: &str = "C:/synchro_balancer/resource/testcase3/synchro_layout.csv";
// const BALANCED_NETWORK_CSV_WRITE_PATH: &str =
//     "C:/synchro_balancer/resource/testcase3/balanced_vol.csv";

#[derive(Parser)]
struct Cli {
    /// Path to the utdf network file
    // #[arg(short = 'p', long = "path")]
    path: path::PathBuf,
}

fn main() {
    let start = time::Instant::now();
    let args = Cli::parse();
    let read_path = args.path.as_path();

    if !read_path.exists() {
        panic!("\nThe path \x1b[1;31mdoes not\x1b[0m exist.\n");
    }

    if !read_path.is_file() {
        panic!("\nThe path \x1b[1;31mdoes not\x1b[0m lead to a file.\n");
    }

    match read_path.extension() {
        None => panic!("\nFilename \x1b[1;31mhas no\x1b[0m extension.\n"),
        Some(ext) => {
            if ext != "csv" {
                panic!("\nFile \x1b[1;31mis not\x1b[0m a csv file.\n");
            }
        }
    }

    ///////////////

    let text = fs::read_to_string(read_path).unwrap().as_lowercase();
    let utdf = Utdf::new(&text);

    let network = network::Network::new(&utdf);
    // dbg!(&network.nodes);

    let network_balanced = network.get_balanced_network();
    // dbg!(&network_balanced.nodes)

    ///////////////

    let read_file_dir = read_path.parent().unwrap();
    let read_filename = read_path.file_stem().unwrap();

    let write_filename = [read_filename.to_str().unwrap(), "_balanced_volume.csv"].join("");
    let write_path = read_file_dir.join(write_filename);

    Utdf::write_volume(network_balanced, write_path);

    /////////////

    let duration = start.elapsed();
    println!("duration = {:?}", duration);

    // serde_json::to_writer_pretty(
    //     std::fs::File::create("to_json.json").unwrap(),
    //     &network_balanced,
    // )
    // .unwrap();

    // let mut app = graph::App {
    //     network,
    //     exit: false,
    // };
    // let _ = ratatui::run(|terminal| app.run(terminal));
}
