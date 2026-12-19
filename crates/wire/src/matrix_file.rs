//! The Matrix and the file it is kept in. The Matrix is the Herdr sessions
//! configured, one archive of `Configuration` in the place's state directory:
//! the configuration tool writes the first one, where there is none, and from
//! then on the Nexus alone writes it, whole, at each Configure. Each stages its
//! bytes in a file of its own beside it: the Nexus in `<file>.next`, the tool
//! in `<file>.<its process id>`, so neither touches the other's.
//!
//! Where there is no file, the Nexus holds no session and the Codex threads
//! alone are listed. A file of another format is not read: it does not restore
//! as this Matrix, and the Nexus does not start from it. There is no upgrade;
//! the place is given a new file by the configuration tool once that file is
//! taken away. The file carries no mark of the type it holds, as the nexus
//! library offers none: another format is told by its failing to restore, not
//! by a digest.

use message_contract::matrix::Configuration;
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Why the Matrix file could not be read or written.
#[derive(Debug)]
pub enum MatrixFileError {
    /// The file could not be read or written.
    Unreachable {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The file is not an archive of this Matrix: not a Matrix, or one of
    /// another format.
    Unarchived { path: PathBuf, error: String },
    /// A file is there already, and only the Nexus writes over it.
    Present { path: PathBuf },
}

impl std::fmt::Display for MatrixFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreachable { path, error } => write!(formatter, "{}: {error}", path.display()),
            Self::Unarchived { path, error } => write!(
                formatter,
                "{}: not a Matrix of this format (another one is not read): {error}",
                path.display()
            ),
            Self::Present { path } => write!(
                formatter,
                "{}: a Matrix file is there already; only the Nexus writes over it",
                path.display()
            ),
        }
    }
}

impl std::error::Error for MatrixFileError {}

/// The Matrix file at one path.
pub struct MatrixFile {
    path: PathBuf,
}

impl MatrixFile {
    /// The file at `path`, whatever it is called.
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// The file of a place, in its state directory.
    pub fn in_state(state: &Path) -> Self {
        Self::at(state.join(crate::MATRIX_FILE_NAME))
    }

    /// The archive at the path, restored; none where there is no file. A file
    /// of another format is refused, `Unarchived`.
    pub fn read(&self) -> Result<Option<Configuration>, MatrixFileError> {
        let bytes = match std::fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(self.unreachable(error)),
        };
        Signal::<Configuration>::from(bytes)
            .restore()
            .map(Some)
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })
    }

    /// The Matrix archived whole beside the path, then renamed over it, so a
    /// reader sees the old file or the new and never half of one. The Nexus
    /// alone writes so, staging in `<file>.next`, which is the Nexus's alone.
    pub fn write(&self, configuration: &Configuration) -> Result<(), MatrixFileError> {
        let next = self.beside(".next");
        self.staged(
            &next,
            configuration,
            std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true),
        )?;
        std::fs::rename(&next, &self.path).map_err(|error| self.unreachable(error))
    }

    /// The first Matrix of a place, written only where there is none. A file
    /// there is found first, `Present`, and nothing is written. The Matrix is
    /// archived whole in a file of this writer's own beside the path, named
    /// after its process and made new, never the Nexus's `.next`, so a Nexus
    /// writing at the same time loses nothing; then linked to the path, which
    /// the file system refuses where a file came there meanwhile, `Present`;
    /// then the file of its own is removed.
    pub fn create(&self, configuration: &Configuration) -> Result<(), MatrixFileError> {
        self.absent()?;
        let own = self.beside(&format!(".{}", std::process::id()));
        if let Err(error) = self.staged(
            &own,
            configuration,
            std::fs::OpenOptions::new().write(true).create_new(true),
        ) {
            // A file of that name that was there already is not this
            // writer's, and is left as it is.
            if !matches!(&error, MatrixFileError::Unreachable { error, .. } if error.kind() == std::io::ErrorKind::AlreadyExists)
            {
                let _ = std::fs::remove_file(&own);
            }
            return Err(error);
        }
        let linked = std::fs::hard_link(&own, &self.path);
        let _ = std::fs::remove_file(&own);
        match linked {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(MatrixFileError::Present {
                    path: self.path.clone(),
                })
            }
            Err(error) => Err(self.unreachable(error)),
        }
    }

    /// Nothing at the path, of any kind: a file there, or anything else, is
    /// `Present`.
    fn absent(&self) -> Result<(), MatrixFileError> {
        match std::fs::symlink_metadata(&self.path) {
            Ok(_) => Err(MatrixFileError::Present {
                path: self.path.clone(),
            }),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(self.unreachable(error)),
        }
    }

    /// The path beside the Matrix file's, with what is given after its name.
    fn beside(&self, after: &str) -> PathBuf {
        let mut beside = self.path.clone().into_os_string();
        beside.push(after);
        PathBuf::from(beside)
    }

    /// The Matrix archived whole, then written and synced in the file beside
    /// the path, opened as `opening` says.
    fn staged(
        &self,
        staging: &Path,
        configuration: &Configuration,
        opening: &std::fs::OpenOptions,
    ) -> Result<(), MatrixFileError> {
        let archive = configuration
            .signalize()
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })?;
        let mut file = opening
            .open(staging)
            .map_err(|error| self.unreachable_at(staging, error))?;
        file.write_all(archive.bytes())
            .and_then(|()| file.sync_all())
            .map_err(|error| self.unreachable_at(staging, error))
    }

    fn unreachable_at(&self, path: &Path, error: std::io::Error) -> MatrixFileError {
        MatrixFileError::Unreachable {
            path: path.to_path_buf(),
            error,
        }
    }

    fn unreachable(&self, error: std::io::Error) -> MatrixFileError {
        MatrixFileError::Unreachable {
            path: self.path.clone(),
            error,
        }
    }
}
