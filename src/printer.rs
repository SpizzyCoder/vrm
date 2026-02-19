use crate::Args;
use std::fmt::Display;

pub struct Printer {
    verbose: bool,
    quiet: bool,
}

impl Printer {
    pub fn new(args: &Args) -> Self {
        return Self {
            verbose: args.verbose,
            quiet: args.quiet,
        };
    }

    pub fn stdout(&self, message: impl Display) {
        if !self.quiet {
            println!["{}", message];
        }
    }

    pub fn stderr(&self, message: impl Display) {
        eprintln!["{}", message];
    }

    pub fn verbose(&self, message: impl Display) {
        if self.verbose {
            self.stdout(message);
        }
    }
}
