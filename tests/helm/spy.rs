//! A backend that runs `pull` on the real `helm` and remembers where it was told to write, so a
//! test can check that `Chart::fetch` removed that directory.

use std::path::PathBuf;
use std::sync::Mutex;

use helm_rs::cli::Cli;
use helm_rs::command::{Pull, Pulled};
use helm_rs::{Backend, Execute, GlobalOptions, Helm};

use super::home::Home;

/// The real CLI plus the destinations of every `pull`.
pub struct Spy {
    cli: Cli,
    destinations: Mutex<Vec<PathBuf>>,
}

impl Backend for Spy {}

impl Execute<Pull> for Spy {
    fn execute(
        &self,
        options: &GlobalOptions,
        command: &Pull,
    ) -> impl Future<Output = helm_rs::Result<Pulled>> + Send {
        self.destinations
            .lock()
            .expect("lock")
            .extend(command.destination.clone());

        self.cli.execute(options, command)
    }
}

impl Spy {
    /// Helm 4 against `home` only, wrapped in a spy.
    pub async fn helm(home: &Home) -> Helm<Self> {
        let cli = Cli::detect().await.expect("helm 4 on PATH");

        Helm::new(Self {
            cli,
            destinations: Mutex::new(Vec::new()),
        })
        .with_options(home.helm().await.options().clone())
    }
}

/// The directories `helm` was told to write to, which must be gone.
pub fn assert_cleaned_up(helm: &Helm<Spy>, pulls: usize) {
    let destinations = helm.backend().destinations.lock().expect("lock");

    assert_eq!(destinations.len(), pulls);

    for destination in destinations.iter() {
        assert!(
            !destination.exists(),
            "{} left behind",
            destination.display()
        );
    }
}
