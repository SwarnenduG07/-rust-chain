//! Demo Blockchain Template CLI library.
#![warn(missing_docs)]

mod chain_spec;
#[macro_use]
mod service;
mod cli;
mod command;

fn main() -> sc_cli::Result<()> {
	let version = sc_cli::VersionInfo {
		name: "Demo Blockchain",
		commit: env!("VERGEN_SHA_SHORT"),
		version: env!("CARGO_PKG_VERSION"),
		executable_name: "utxo-workshop",
		author: "Sunny",
		description: "UTXO Blockchain",
		support_url: "",
		copyright_start_year: 2024,
	};

	command::run(version)
}
