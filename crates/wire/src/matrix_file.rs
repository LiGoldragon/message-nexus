//! The Matrix and the file it is kept in. The Matrix is the Herdr sessions
//! configured, one archive of `Configuration` in the place's state directory:
//! the configuration tool writes the first one, where there is none, and from
//! then on the Nexus alone writes it, whole, at each Configure. Each stages its
//! bytes in a file of its own beside it, named by the temporary-file library as
//! it makes it, so neither touches the other's.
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
use tempfile::NamedTempFile;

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
    /// alone writes so, staging in a file of its own, named by the
    /// temporary-file library.
    pub fn write(&self, configuration: &Configuration) -> Result<(), MatrixFileError> {
        self.archived_beside(configuration)?
            .persist(&self.path)
            .map(|_| ())
            .map_err(|persisting| self.unreachable(persisting.error))
    }

    /// The first Matrix of a place, written only where there is none. A file
    /// there is found first, `Present`, and nothing is written. The Matrix is
    /// archived whole in a file of this writer's own beside the path, named by
    /// the temporary-file library, so a Nexus writing at the same time loses
    /// nothing; then it is linked to the path, which the file system refuses
    /// where a file came there meanwhile, `Present`; the file of its own is
    /// removed where it does not become the file.
    pub fn create(&self, configuration: &Configuration) -> Result<(), MatrixFileError> {
        self.absent()?;
        match self
            .archived_beside(configuration)?
            .persist_noclobber(&self.path)
        {
            Ok(_) => Ok(()),
            Err(persisting) if persisting.error.kind() == std::io::ErrorKind::AlreadyExists => {
                Err(MatrixFileError::Present {
                    path: self.path.clone(),
                })
            }
            Err(persisting) => Err(self.unreachable(persisting.error)),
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

    /// The Matrix archived whole, and kept on disk, in a file of its own in
    /// the directory of the path, which becomes the file. The file's name is
    /// the temporary-file library's, made only where nothing has it, so two
    /// writers never share one; it is removed where it does not become the
    /// file.
    fn archived_beside(
        &self,
        configuration: &Configuration,
    ) -> Result<NamedTempFile, MatrixFileError> {
        let archive = configuration
            .signalize()
            .map_err(|error| MatrixFileError::Unarchived {
                path: self.path.clone(),
                error: error.to_string(),
            })?;
        // A path of a file has a directory, empty where it is relative to
        // the working one; only a root or an empty path has none.
        let directory = self
            .path
            .parent()
            .ok_or_else(|| self.unreachable(std::io::ErrorKind::InvalidInput.into()))?;
        let mut staged =
            NamedTempFile::new_in(directory).map_err(|error| self.unreachable(error))?;
        staged
            .write_all(archive.bytes())
            .and_then(|()| staged.as_file().sync_all())
            .map_err(|error| self.unreachable(error))?;
        Ok(staged)
    }

    fn unreachable(&self, error: std::io::Error) -> MatrixFileError {
        MatrixFileError::Unreachable {
            path: self.path.clone(),
            error,
        }
    }
}
