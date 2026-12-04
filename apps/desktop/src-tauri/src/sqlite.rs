// Thin SQLite binding for the desktop history store. All pointers stay in this module.
#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::marker::PhantomData;
use std::path::Path;
use std::ptr::{self, NonNull};
use std::slice;

type Handle = *mut c_void;
type Destructor = Option<unsafe extern "C" fn(Handle)>;

const OK: c_int = 0;
const ROW: c_int = 100;
const DONE: c_int = 101;
const OPEN_READWRITE_CREATE: c_int = 0x0000_0002 | 0x0000_0004;

#[cfg_attr(windows, link(name = "winsqlite3"))]
#[cfg_attr(not(windows), link(name = "sqlite3"))]
unsafe extern "C" {
    fn sqlite3_open_v2(
        path: *const c_char,
        db: *mut Handle,
        flags: c_int,
        vfs: *const c_char,
    ) -> c_int;
    fn sqlite3_close(db: Handle) -> c_int;
    fn sqlite3_errmsg(db: Handle) -> *const c_char;
    fn sqlite3_busy_timeout(db: Handle, ms: c_int) -> c_int;
    fn sqlite3_prepare_v2(
        db: Handle,
        sql: *const c_char,
        bytes: c_int,
        stmt: *mut Handle,
        tail: *mut *const c_char,
    ) -> c_int;
    fn sqlite3_finalize(stmt: Handle) -> c_int;
    fn sqlite3_bind_int64(stmt: Handle, index: c_int, value: i64) -> c_int;
    fn sqlite3_bind_text(
        stmt: Handle,
        index: c_int,
        value: *const c_char,
        bytes: c_int,
        destructor: Destructor,
    ) -> c_int;
    fn sqlite3_step(stmt: Handle) -> c_int;
    fn sqlite3_column_int64(stmt: Handle, col: c_int) -> i64;
    fn sqlite3_column_text(stmt: Handle, col: c_int) -> *const u8;
    fn sqlite3_column_bytes(stmt: Handle, col: c_int) -> c_int;
}

pub(crate) enum Param<'a> {
    Integer(i64),
    Text(&'a str),
}

pub(crate) struct Database(NonNull<c_void>);

impl Database {
    pub(crate) fn open(path: &Path) -> Result<Self, String> {
        let path = path
            .to_str()
            .ok_or("The history database path is not UTF-8.")?;
        let path = CString::new(path).map_err(|error| error.to_string())?;
        let mut raw = ptr::null_mut();
        // SQLite initializes raw even when it can only return an error connection.
        let code =
            unsafe { sqlite3_open_v2(path.as_ptr(), &mut raw, OPEN_READWRITE_CREATE, ptr::null()) };
        let db = Self(NonNull::new(raw).ok_or_else(|| format!("Could not open SQLite ({code})."))?);
        db.check(code)?;
        // The handle is open and owned by db.
        db.check(unsafe { sqlite3_busy_timeout(db.0.as_ptr(), 3_000) })?;
        Ok(db)
    }

    fn check(&self, code: c_int) -> Result<(), String> {
        if code == OK {
            return Ok(());
        }
        // SQLite's error text is NUL-terminated and valid until another call on this connection.
        let message = unsafe { CStr::from_ptr(sqlite3_errmsg(self.0.as_ptr())) };
        Err(format!("SQLite ({code}): {}", message.to_string_lossy()))
    }

    pub(crate) fn prepare<'db, 'text>(
        &'db self,
        sql: &str,
        params: &[Param<'text>],
    ) -> Result<Statement<'db, 'text>, String> {
        let sql = CString::new(sql).map_err(|error| error.to_string())?;
        let mut raw = ptr::null_mut();
        // With a byte count of -1, SQLite reads the NUL-terminated SQL supplied by CString.
        self.check(unsafe {
            sqlite3_prepare_v2(self.0.as_ptr(), sql.as_ptr(), -1, &mut raw, ptr::null_mut())
        })?;
        let statement = Statement {
            raw: NonNull::new(raw).ok_or("SQLite did not prepare a statement.")?,
            db: self,
            text: PhantomData,
            has_row: false,
        };
        for (offset, param) in params.iter().enumerate() {
            let index = c_int::try_from(offset + 1).map_err(|error| error.to_string())?;
            let code = match param {
                // The statement is live and owned by statement.
                Param::Integer(value) => unsafe {
                    sqlite3_bind_int64(statement.raw.as_ptr(), index, *value)
                },
                Param::Text(value) => {
                    let bytes = c_int::try_from(value.len()).map_err(|error| error.to_string())?;
                    // A NULL destructor means SQLITE_STATIC. Statement borrows the text until finalization.
                    unsafe {
                        sqlite3_bind_text(
                            statement.raw.as_ptr(),
                            index,
                            value.as_ptr().cast(),
                            bytes,
                            None,
                        )
                    }
                }
            };
            self.check(code)?;
        }
        Ok(statement)
    }

    pub(crate) fn execute(&self, sql: &str, params: &[Param<'_>]) -> Result<(), String> {
        if self.prepare(sql, params)?.next()? {
            return Err("SQLite returned rows for an update statement.".to_owned());
        }
        Ok(())
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        // Statements borrow the connection, so none can remain when it closes.
        unsafe { sqlite3_close(self.0.as_ptr()) };
    }
}

pub(crate) struct Statement<'db, 'text> {
    raw: NonNull<c_void>,
    db: &'db Database,
    text: PhantomData<&'text str>,
    has_row: bool,
}

impl Statement<'_, '_> {
    pub(crate) fn next(&mut self) -> Result<bool, String> {
        // Stepping a live statement invalidates the previous row. Column values are copied out.
        let code = unsafe { sqlite3_step(self.raw.as_ptr()) };
        self.has_row = code == ROW;
        match code {
            ROW | DONE => Ok(self.has_row),
            code => self.db.check(code).map(|()| false),
        }
    }

    pub(crate) fn integer(&self, column: c_int) -> i64 {
        assert!(self.has_row);
        // The statement is positioned on a row. SQLite returns an integer by value.
        unsafe { sqlite3_column_int64(self.raw.as_ptr(), column) }
    }

    pub(crate) fn text(&self, column: c_int) -> Result<String, String> {
        assert!(self.has_row);
        // The column buffer is owned by SQLite and valid until this statement advances or finalizes.
        let bytes = unsafe { sqlite3_column_text(self.raw.as_ptr(), column) };
        if bytes.is_null() {
            return Err("SQLite returned an empty text column.".to_owned());
        }
        // column_bytes supplies the length of the UTF-8 buffer from column_text.
        let length = unsafe { sqlite3_column_bytes(self.raw.as_ptr(), column) } as usize;
        let value = unsafe { slice::from_raw_parts(bytes, length) };
        String::from_utf8(value.to_vec()).map_err(|error| error.to_string())
    }
}

impl Drop for Statement<'_, '_> {
    fn drop(&mut self) {
        // Finalization happens while the connection and all bound text are still valid.
        unsafe { sqlite3_finalize(self.raw.as_ptr()) };
    }
}
