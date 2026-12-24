//! Stream option parsing, split out of `stream.rs` to keep it under the
//! 2000-line cap.

use super::*;

pub(super) fn init_read_state_from_options(
    path_value: f64,
    options_value: f64,
    supplied_fd: Option<(i32, Option<f64>)>,
) -> StreamState {
    let mut state = StreamState::new(StreamKind::Read);
    state.path = path_from_value(path_value);
    state.flags = file_options_flag(options_value, "r");
    state.high_water_mark =
        option_usize_default(options_value, b"highWaterMark", READ_STREAM_DEFAULT_HWM);
    state.start = option_u64(options_value, b"start");
    state.end = option_u64(options_value, b"end");
    state.position = state.start.unwrap_or(0);
    state.encoding = fs_encoding_option(options_value).filter(|encoding| encoding != "buffer");
    state.auto_close = option_bool_default(options_value, b"autoClose", true);
    state.emit_close = option_bool_default(options_value, b"emitClose", true);

    if let Some((fd, handle)) =
        supplied_fd.or_else(|| options_fd(options_value).map(|fd| (fd, None)))
    {
        state.fd = Some(fd);
        state.owner = handle.map(FdOwner::FileHandle).unwrap_or(FdOwner::External);
        state.position = state.start.unwrap_or_else(|| current_position_for_fd(fd));
        state.opened = fd_is_registered(fd);
        if !state.opened {
            state.error_msg = Some("bad file descriptor".to_string());
        }
        return state;
    }

    if let Some(fd) = numeric_fd_value(path_value) {
        state.fd = Some(fd);
        state.owner = FdOwner::External;
        state.position = state.start.unwrap_or_else(|| current_position_for_fd(fd));
        state.opened = fd_is_registered(fd);
        if !state.opened {
            state.error_msg = Some("bad file descriptor".to_string());
        }
        return state;
    }

    let flag_value = make_flag_value(&state.flags);
    match unsafe { fs_open_sync_result(path_value, flag_value) } {
        Ok(fd) => {
            state.fd = Some(fd);
            state.owner = FdOwner::Path;
            state.opened = true;
        }
        Err((err, path)) => {
            state.error_msg = Some(err.to_string());
            state.open_failure = Some(FsReadFailure::open(err, &path));
        }
    }
    state
}

/// The Buffer tag of `createWriteStream`'s `encoding` option.
fn write_encoding_tag(name: &str) -> i32 {
    let value = crate::string::js_string_from_bytes(name.as_ptr(), name.len() as u32);
    let value = f64::from_bits(JSValue::string_ptr(value).bits());
    if name == "buffer" {
        // Node's option check lets it pass; the stream's own does not.
        crate::node_stream::default_encoding_name(value);
    }
    if crate::buffer::js_buffer_is_encoding(value) == 0 {
        crate::fs::validate::throw_type_error_with_code(
            &format!("The argument 'encoding' is invalid encoding. Received '{name}'"),
            "ERR_INVALID_ARG_VALUE",
        );
    }
    crate::buffer::js_encoding_tag_from_value(value)
}

pub(super) fn init_write_state_from_options(
    path_value: f64,
    options_value: f64,
    supplied_fd: Option<(i32, Option<f64>)>,
) -> StreamState {
    // Reading an option can allocate or run a getter.
    let scope = crate::gc::RuntimeHandleScope::new();
    let path = scope.root_nanbox_f64(path_value);
    let options = scope.root_nanbox_f64(options_value);
    let supplied_fd =
        supplied_fd.map(|(fd, handle)| (fd, handle.map(|handle| scope.root_nanbox_f64(handle))));
    let mut state = StreamState::new(StreamKind::Write);
    if let Some(name) = fs_encoding_option(options.get_nanbox_f64()).filter(|name| !name.is_empty())
    {
        state.default_encoding = write_encoding_tag(&name);
    }
    state.path = path_from_value(path.get_nanbox_f64());
    state.flags = file_options_flag(options.get_nanbox_f64(), "w");
    if write_mode_option_valid(options.get_nanbox_f64()) {
        state.mode = write_mode_from_options(options.get_nanbox_f64());
    } else {
        state.mode_error = Some(invalid_write_mode(options.get_nanbox_f64()));
    }
    state.high_water_mark = option_usize_default(
        options.get_nanbox_f64(),
        b"highWaterMark",
        WRITE_STREAM_DEFAULT_HWM,
    );
    state.start = option_u64(options.get_nanbox_f64(), b"start");
    state.position = state.start.unwrap_or(0);
    state.auto_close = option_bool_default(options.get_nanbox_f64(), b"autoClose", true);
    state.emit_close = option_bool_default(options.get_nanbox_f64(), b"emitClose", true);

    if let Some((fd, handle)) =
        supplied_fd.or_else(|| options_fd(options.get_nanbox_f64()).map(|fd| (fd, None)))
    {
        state.fd = Some(fd);
        state.owner = handle.map_or(FdOwner::External, |handle| {
            FdOwner::FileHandle(handle.get_nanbox_f64())
        });
        state.opened = fd_is_registered(fd);
        state.position =
            if matches!(state.flags.as_str(), "a" | "a+" | "ax" | "ax+") || fd_append_mode(fd) {
                end_position_for_fd(fd)
            } else {
                state.start.unwrap_or_else(|| current_position_for_fd(fd))
            };
        if !state.opened {
            state.error_msg = Some("bad file descriptor".to_string());
        }
        return state;
    }

    if let Some(fd) = numeric_fd_value(path.get_nanbox_f64()) {
        state.fd = Some(fd);
        state.owner = FdOwner::External;
        state.opened = fd_is_registered(fd);
        state.position = state.start.unwrap_or_else(|| current_position_for_fd(fd));
        if !state.opened {
            state.error_msg = Some("bad file descriptor".to_string());
        }
        return state;
    }

    // #9493: Node's constructor validates the path and opens it on a later
    // turn (`_construct` → `fs.open` on the pool): `fd` stays `null` and
    // `pending` true until then, and a `process.exit()` in this tick leaves
    // no file behind. The throwing validation stays here, on the calling
    // turn; `write_stream_open_step` performs the open.
    crate::fs::validate::validate_path("path", path.get_nanbox_f64());
    if let Some(decoded) =
        unsafe { decode_path_value(path.get_nanbox_f64()).and_then(crate::fs::FsPath::into_utf8) }
    {
        state.path = decoded;
    }
    state.owner = FdOwner::Path;
    state
}

/// node's `parseFileMode` error for a `{ mode }` `write_mode_option_valid`
/// rejects: a number outside the uint32 range, or any other non-octal value.
fn invalid_write_mode(options_value: f64) -> (&'static str, String) {
    let mode = unsafe { options_field_value(options_value, b"mode") };
    match mode.filter(|mode| mode.is_number()) {
        Some(mode) => {
            let n = f64::from_bits(mode.bits());
            let range = if n.fract() == 0.0 {
                ">= 0 && <= 4294967295"
            } else {
                "an integer"
            };
            (
                "ERR_OUT_OF_RANGE",
                format!(
                    "The value of \"mode\" is out of range. It must be {range}. Received {}",
                    crate::validators::format_range_received(n)
                ),
            )
        }
        None => (
            "ERR_INVALID_ARG_VALUE",
            "The argument 'mode' must be a 32-bit unsigned integer or an octal string.".to_string(),
        ),
    }
}
