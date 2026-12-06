//! Unix-compatible extensions to the ASK standard library.

#![stable(feature = "rust1", since = "1.0.0")]
#![doc(cfg(target_os = "ask"))]

#[stable(feature = "rust1", since = "1.0.0")]
pub use crate::os::ask::ffi;

/// Unix-compatible filesystem extensions.
#[stable(feature = "rust1", since = "1.0.0")]
pub mod fs {
    use crate::os::fd::AsRawFd;
    use crate::sys::{AsInner, AsInnerMut, ask_error};
    use crate::{fs, io};

    #[stable(feature = "rust1", since = "1.0.0")]
    pub use crate::os::ask::fs::{FileTypeExt, PermissionsExt, symlink};

    /// Unix-compatible extensions to a file builder.
    #[stable(feature = "open_options_ext", since = "1.10.0")]
    pub trait OpenOptionsExt {
        /// Sets file creation permissions before applying the process umask.
        #[stable(feature = "open_options_ext", since = "1.10.0")]
        fn mode(&mut self, mode: u32) -> &mut Self;

        /// Replaces the C open flags supplied to the builder.
        /// Access-mode bits are ignored. Unsupported flags or access changes
        /// cause the subsequent open to fail with `InvalidInput`.
        #[stable(feature = "open_options_ext", since = "1.10.0")]
        fn custom_flags(&mut self, flags: i32) -> &mut Self;
    }

    #[stable(feature = "open_options_ext", since = "1.10.0")]
    impl OpenOptionsExt for fs::OpenOptions {
        fn mode(&mut self, mode: u32) -> &mut Self {
            self.as_inner_mut().set_mode(mode);
            self
        }

        fn custom_flags(&mut self, flags: i32) -> &mut Self {
            self.as_inner_mut().custom_flags(flags);
            self
        }
    }

    /// Unix-compatible extensions to file metadata.
    #[stable(feature = "metadata_ext", since = "1.1.0")]
    pub trait MetadataExt {
        /// Returns the compatibility device ID for the mounted filesystem.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn dev(&self) -> u64;
        /// Returns the provider node ID.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn ino(&self) -> u64;
        /// Returns the node type and mode bits.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn mode(&self) -> u32;
        /// Returns the hard-link count.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn nlink(&self) -> u64;
        /// Returns the owner UID or the reserved compatibility ID.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn uid(&self) -> u32;
        /// Returns the group GID or the reserved compatibility ID.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn gid(&self) -> u32;
        /// Returns zero because ASK file metadata supplies no device-node ID.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn rdev(&self) -> u64;
        /// Returns the logical size of the file in bytes.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn size(&self) -> u64;
        /// Returns the access time in whole seconds since the Unix epoch.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn atime(&self) -> i64;
        /// Returns the fractional nanoseconds of the access time.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn atime_nsec(&self) -> i64;
        /// Returns the modification time in whole seconds since the Unix epoch.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn mtime(&self) -> i64;
        /// Returns the fractional nanoseconds of the modification time.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn mtime_nsec(&self) -> i64;
        /// Returns the status change time in whole seconds since the Unix epoch.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn ctime(&self) -> i64;
        /// Returns the fractional nanoseconds of the status change time.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn ctime_nsec(&self) -> i64;
        /// Returns the preferred I/O block size in bytes.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn blksize(&self) -> u64;
        /// Returns the allocated size measured in 512-byte blocks.
        #[stable(feature = "metadata_ext", since = "1.1.0")]
        fn blocks(&self) -> u64;
    }

    const NANOS_PER_SECOND: i64 = crate::time::Duration::from_secs(1).as_nanos() as i64;

    #[stable(feature = "metadata_ext", since = "1.1.0")]
    impl MetadataExt for fs::Metadata {
        fn dev(&self) -> u64 {
            self.as_inner().native().mount_id
        }
        fn ino(&self) -> u64 {
            self.as_inner().native().node_id
        }
        fn mode(&self) -> u32 {
            self.as_inner().native().mode
        }
        fn nlink(&self) -> u64 {
            u64::from(self.as_inner().native().links)
        }
        fn uid(&self) -> u32 {
            self.as_inner().native().posix_uid
        }
        fn gid(&self) -> u32 {
            self.as_inner().native().posix_gid
        }
        fn rdev(&self) -> u64 {
            0
        }
        fn size(&self) -> u64 {
            self.as_inner().native().size
        }
        fn atime(&self) -> i64 {
            self.as_inner()
                .native()
                .accessed_ns
                .div_euclid(NANOS_PER_SECOND)
        }
        fn atime_nsec(&self) -> i64 {
            self.as_inner()
                .native()
                .accessed_ns
                .rem_euclid(NANOS_PER_SECOND)
        }
        fn mtime(&self) -> i64 {
            self.as_inner()
                .native()
                .modified_ns
                .div_euclid(NANOS_PER_SECOND)
        }
        fn mtime_nsec(&self) -> i64 {
            self.as_inner()
                .native()
                .modified_ns
                .rem_euclid(NANOS_PER_SECOND)
        }
        fn ctime(&self) -> i64 {
            self.as_inner()
                .native()
                .changed_ns
                .div_euclid(NANOS_PER_SECOND)
        }
        fn ctime_nsec(&self) -> i64 {
            self.as_inner()
                .native()
                .changed_ns
                .rem_euclid(NANOS_PER_SECOND)
        }
        fn blksize(&self) -> u64 {
            self.as_inner().native().posix_blksize
        }
        fn blocks(&self) -> u64 {
            self.as_inner().native().posix_blocks
        }
    }

    /// Unix-compatible extensions to a directory builder.
    #[stable(feature = "dir_builder", since = "1.6.0")]
    pub trait DirBuilderExt {
        /// Sets the requested mode before umask is applied. The default is 0o777.
        #[stable(feature = "dir_builder", since = "1.6.0")]
        fn mode(&mut self, mode: u32) -> &mut Self;
    }

    #[stable(feature = "dir_builder", since = "1.6.0")]
    impl DirBuilderExt for fs::DirBuilder {
        fn mode(&mut self, mode: u32) -> &mut Self {
            self.as_inner_mut().set_mode(mode);
            self
        }
    }

    /// Unix-compatible extensions to a directory listing entry.
    #[stable(feature = "dir_entry_ext", since = "1.1.0")]
    pub trait DirEntryExt {
        /// Returns the provider's node ID from the directory listing.
        /// A synthetic mount entry at the view root returns zero.
        #[stable(feature = "dir_entry_ext", since = "1.1.0")]
        fn ino(&self) -> u64;
    }

    #[stable(feature = "dir_entry_ext", since = "1.1.0")]
    impl DirEntryExt for fs::DirEntry {
        fn ino(&self) -> u64 {
            self.as_inner().node_id()
        }
    }

    /// Positioned I/O on an open file, independent of its shared cursor.
    #[stable(feature = "file_offset", since = "1.15.0")]
    pub trait FileExt {
        /// Reads at an absolute byte offset. A short read can succeed.
        #[stable(feature = "file_offset", since = "1.15.0")]
        fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize>;

        /// Fills the buffer starting at an absolute byte offset.
        #[stable(feature = "rw_exact_all_at", since = "1.33.0")]
        fn read_exact_at(&self, mut buf: &mut [u8], mut offset: u64) -> io::Result<()> {
            while !buf.is_empty() {
                match self.read_at(buf, offset) {
                    Ok(0) => return Err(io::Error::READ_EXACT_EOF),
                    Ok(n) => {
                        buf = &mut buf[n..];
                        if !buf.is_empty() {
                            offset = advance_offset(offset, n)?;
                        }
                    }
                    Err(error) if error.is_interrupted() => {}
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        }

        /// Writes at an absolute byte offset. The file's append flag applies
        /// only to cursor-based writes.
        #[stable(feature = "file_offset", since = "1.15.0")]
        fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize>;

        /// Writes the entire buffer starting at an absolute byte offset.
        #[stable(feature = "rw_exact_all_at", since = "1.33.0")]
        fn write_all_at(&self, mut buf: &[u8], mut offset: u64) -> io::Result<()> {
            while !buf.is_empty() {
                match self.write_at(buf, offset) {
                    Ok(0) => return Err(io::Error::WRITE_ALL_EOF),
                    Ok(n) => {
                        buf = &buf[n..];
                        if !buf.is_empty() {
                            offset = advance_offset(offset, n)?;
                        }
                    }
                    Err(error) if error.is_interrupted() => {}
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        }
    }

    fn advance_offset(offset: u64, count: usize) -> io::Result<u64> {
        offset
            .checked_add(count as u64)
            .ok_or(io::ErrorKind::InvalidInput.into())
    }

    #[stable(feature = "file_offset", since = "1.15.0")]
    impl FileExt for fs::File {
        fn read_at(&self, buf: &mut [u8], offset: u64) -> io::Result<usize> {
            askrust::fd::read(self.as_raw_fd(), buf, Some(offset)).map_err(ask_error)
        }

        fn write_at(&self, buf: &[u8], offset: u64) -> io::Result<usize> {
            askrust::fd::write(self.as_raw_fd(), buf, Some(offset)).map_err(ask_error)
        }
    }
}

/// Unix-compatible file descriptor types and traits.
#[stable(feature = "rust1", since = "1.0.0")]
pub mod io {
    #[stable(feature = "rust1", since = "1.0.0")]
    pub use crate::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
}

/// Common Unix-compatible extension traits and file descriptor types.
#[stable(feature = "rust1", since = "1.0.0")]
pub mod prelude {
    #[doc(no_inline)]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub use super::ffi::{OsStrExt, OsStringExt};
    #[doc(no_inline)]
    #[stable(feature = "file_offset", since = "1.15.0")]
    pub use super::fs::FileExt;
    #[doc(no_inline)]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub use super::fs::{
        DirBuilderExt, DirEntryExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt,
    };
    #[doc(no_inline)]
    #[stable(feature = "rust1", since = "1.0.0")]
    pub use super::io::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};
}
