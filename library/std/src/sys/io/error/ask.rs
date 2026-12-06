//! ASK runtime codes and hosted POSIX errno occupy distinct raw ranges.

use crate::{fmt, io};

const HOSTED_NATIVE_BASE: i32 = i32::MIN;

pub(crate) fn from_native(error: askrust::Error) -> io::Error {
    let code = i32::from(error.code());
    let raw = if askrust::error::hosted_errno().is_some() {
        HOSTED_NATIVE_BASE + code
    } else {
        code
    };
    io::Error::from_raw_os_error(raw)
}

pub fn errno() -> io::RawOsError {
    askrust::error::hosted_errno().unwrap_or(0)
}

pub fn is_interrupted(code: io::RawOsError) -> bool {
    classify(code) == askrust::error::code::INTERRUPTED
}

fn classify(raw: io::RawOsError) -> u16 {
    if askrust::error::hosted_errno().is_none() {
        return u16::try_from(raw).unwrap_or_default();
    }
    if raw >= 0 {
        return askrust::error::errno_info(raw).0;
    }
    (raw - HOSTED_NATIVE_BASE).try_into().unwrap_or_default()
}

pub fn decode_error_kind(raw: io::RawOsError) -> io::ErrorKind {
    use askrust::error::code;
    match classify(raw) {
        code::NOT_FOUND => io::ErrorKind::NotFound,
        code::PERMISSION_DENIED => io::ErrorKind::PermissionDenied,
        code::CONNECTION_REFUSED => io::ErrorKind::ConnectionRefused,
        code::CONNECTION_RESET => io::ErrorKind::ConnectionReset,
        code::CONNECTION_ABORTED => io::ErrorKind::ConnectionAborted,
        code::NOT_CONNECTED => io::ErrorKind::NotConnected,
        code::ADDR_IN_USE => io::ErrorKind::AddrInUse,
        code::ADDR_NOT_AVAILABLE => io::ErrorKind::AddrNotAvailable,
        code::BROKEN_PIPE => io::ErrorKind::BrokenPipe,
        code::ALREADY_EXISTS => io::ErrorKind::AlreadyExists,
        code::WOULD_BLOCK => io::ErrorKind::WouldBlock,
        code::INVALID_INPUT => io::ErrorKind::InvalidInput,
        code::INVALID_DATA => io::ErrorKind::InvalidData,
        code::TIMED_OUT => io::ErrorKind::TimedOut,
        code::WRITE_ZERO => io::ErrorKind::WriteZero,
        code::INTERRUPTED => io::ErrorKind::Interrupted,
        code::UNSUPPORTED => io::ErrorKind::Unsupported,
        code::UNEXPECTED_EOF => io::ErrorKind::UnexpectedEof,
        code::OUT_OF_MEMORY => io::ErrorKind::OutOfMemory,
        code::QUOTA_EXCEEDED => io::ErrorKind::QuotaExceeded,
        code::RESOURCE_BUSY => io::ErrorKind::ResourceBusy,
        code::NOT_A_DIRECTORY => io::ErrorKind::NotADirectory,
        code::IS_A_DIRECTORY => io::ErrorKind::IsADirectory,
        code::DIRECTORY_NOT_EMPTY => io::ErrorKind::DirectoryNotEmpty,
        code::READ_ONLY_FILESYSTEM => io::ErrorKind::ReadOnlyFilesystem,
        code::CROSSES_DEVICES => io::ErrorKind::CrossesDevices,
        code::INVALID_FILENAME => io::ErrorKind::InvalidFilename,
        code::STORAGE_FULL => io::ErrorKind::StorageFull,
        code::STALE_NETWORK_FILE_HANDLE => io::ErrorKind::StaleNetworkFileHandle,
        code::OTHER => io::ErrorKind::Other,
        code::IN_PROGRESS => io::ErrorKind::InProgress,
        code::ARGUMENT_LIST_TOO_LONG => io::ErrorKind::ArgumentListTooLong,
        code::DEADLOCK => io::ErrorKind::Deadlock,
        code::FILE_TOO_LARGE => io::ErrorKind::FileTooLarge,
        code::HOST_UNREACHABLE => io::ErrorKind::HostUnreachable,
        code::FILESYSTEM_LOOP => io::ErrorKind::FilesystemLoop,
        code::TOO_MANY_LINKS => io::ErrorKind::TooManyLinks,
        code::NETWORK_DOWN => io::ErrorKind::NetworkDown,
        code::NETWORK_UNREACHABLE => io::ErrorKind::NetworkUnreachable,
        code::NOT_SEEKABLE => io::ErrorKind::NotSeekable,
        code::EXECUTABLE_FILE_BUSY => io::ErrorKind::ExecutableFileBusy,
        code::TOO_MANY_OPEN_FILES => io::ErrorKind::TooManyOpenFiles,
        code::INPUT_OUTPUT_ERROR => io::ErrorKind::InputOutputError,
        _ => io::ErrorKind::Uncategorized,
    }
}

pub fn format_error(raw: io::RawOsError, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if raw >= 0 && askrust::error::hosted_errno().is_some() {
        return f.write_str(askrust::error::errno_info(raw).1);
    }
    match classify(raw) {
        0 => f.write_str("unknown ASK runtime error"),
        code => f.write_str(askrust::Error::from_code(code).description()),
    }
}
