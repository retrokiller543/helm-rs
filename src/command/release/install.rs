use super::ReleaseName;
use super::shared::release_command;
use crate::backend::Command;
use crate::command::ChartRef;
use crate::release::Release;

release_command! {
    /// `helm install -o json` (`pkg/cmd/install.go`, `pkg/action/install.go`): installs a chart and
    /// returns the release Helm recorded (with `dry_run` set, the one it would record).
    Install {
        required {
            /// The `NAME` argument, `--generate-name` or `--name-template`.
            name: ReleaseName,
        }
        flags {
            /// Flag `--hide-notes`: leave the notes out of the output.
            hide_notes: bool = false,
            /// Flag `--hide-secret`: hide Secrets in a dry-run (Helm requires a dry-run mode with it).
            hide_secret: bool = false,
            /// Flag `--render-subchart-notes`: include the subcharts' notes.
            render_subchart_notes: bool = false,
            /// Flag `--replace`: reuse the name of a deleted release that is still in the history.
            replace: bool = false,
            /// Flag `--server-side`, a boolean here that Helm defaults to true.
            server_side: Option<bool> = None,
        }
    }
}

impl Install {
    /// An install of `chart` under `name` with every other setting left to Helm.
    #[must_use]
    pub fn new(name: ReleaseName, chart: ChartRef) -> Self {
        Self::with_defaults(chart, name)
    }
}

impl Command for Install {
    type Output = Release;
}
