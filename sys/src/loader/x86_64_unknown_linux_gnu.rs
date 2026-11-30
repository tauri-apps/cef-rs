#![allow(non_snake_case, clippy::missing_safety_doc, clippy::too_many_arguments)]
// The functions below shadow the linked functions of the same name.
pub use crate::bindings::*;

pub(crate) struct Functions {
    pub cef_api_hash: unsafe extern "C" fn(
        version: ::std::os::raw::c_int,
        entry: ::std::os::raw::c_int,
    ) -> *const ::std::os::raw::c_char,
    pub cef_api_version: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_string_wide_set: unsafe extern "C" fn(
        src: *const wchar_t,
        src_len: usize,
        output: *mut cef_string_wide_t,
        copy: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf8_set: unsafe extern "C" fn(
        src: *const ::std::os::raw::c_char,
        src_len: usize,
        output: *mut cef_string_utf8_t,
        copy: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf16_set: unsafe extern "C" fn(
        src: *const char16_t,
        src_len: usize,
        output: *mut cef_string_utf16_t,
        copy: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_string_wide_clear: unsafe extern "C" fn(str_: *mut cef_string_wide_t),
    pub cef_string_utf8_clear: unsafe extern "C" fn(str_: *mut cef_string_utf8_t),
    pub cef_string_utf16_clear: unsafe extern "C" fn(str_: *mut cef_string_utf16_t),
    pub cef_string_wide_cmp: unsafe extern "C" fn(
        str1: *const cef_string_wide_t,
        str2: *const cef_string_wide_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf8_cmp: unsafe extern "C" fn(
        str1: *const cef_string_utf8_t,
        str2: *const cef_string_utf8_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf16_cmp: unsafe extern "C" fn(
        str1: *const cef_string_utf16_t,
        str2: *const cef_string_utf16_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_wide_to_utf8: unsafe extern "C" fn(
        src: *const wchar_t,
        src_len: usize,
        output: *mut cef_string_utf8_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf8_to_wide: unsafe extern "C" fn(
        src: *const ::std::os::raw::c_char,
        src_len: usize,
        output: *mut cef_string_wide_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_wide_to_utf16: unsafe extern "C" fn(
        src: *const wchar_t,
        src_len: usize,
        output: *mut cef_string_utf16_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf16_to_wide: unsafe extern "C" fn(
        src: *const char16_t,
        src_len: usize,
        output: *mut cef_string_wide_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf8_to_utf16: unsafe extern "C" fn(
        src: *const ::std::os::raw::c_char,
        src_len: usize,
        output: *mut cef_string_utf16_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf16_to_utf8: unsafe extern "C" fn(
        src: *const char16_t,
        src_len: usize,
        output: *mut cef_string_utf8_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_ascii_to_wide: unsafe extern "C" fn(
        src: *const ::std::os::raw::c_char,
        src_len: usize,
        output: *mut cef_string_wide_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_ascii_to_utf16: unsafe extern "C" fn(
        src: *const ::std::os::raw::c_char,
        src_len: usize,
        output: *mut cef_string_utf16_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_userfree_wide_alloc: unsafe extern "C" fn() -> cef_string_userfree_wide_t,
    pub cef_string_userfree_utf8_alloc: unsafe extern "C" fn() -> cef_string_userfree_utf8_t,
    pub cef_string_userfree_utf16_alloc: unsafe extern "C" fn() -> cef_string_userfree_utf16_t,
    pub cef_string_userfree_wide_free: unsafe extern "C" fn(str_: cef_string_userfree_wide_t),
    pub cef_string_userfree_utf8_free: unsafe extern "C" fn(str_: cef_string_userfree_utf8_t),
    pub cef_string_userfree_utf16_free: unsafe extern "C" fn(str_: cef_string_userfree_utf16_t),
    pub cef_string_utf16_to_lower: unsafe extern "C" fn(
        src: *const char16_t,
        src_len: usize,
        output: *mut cef_string_utf16_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_utf16_to_upper: unsafe extern "C" fn(
        src: *const char16_t,
        src_len: usize,
        output: *mut cef_string_utf16_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_list_alloc: unsafe extern "C" fn() -> cef_string_list_t,
    pub cef_string_list_size: unsafe extern "C" fn(list: cef_string_list_t) -> usize,
    pub cef_string_list_value: unsafe extern "C" fn(
        list: cef_string_list_t,
        index: usize,
        value: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_list_append:
        unsafe extern "C" fn(list: cef_string_list_t, value: *const cef_string_t),
    pub cef_string_list_clear: unsafe extern "C" fn(list: cef_string_list_t),
    pub cef_string_list_free: unsafe extern "C" fn(list: cef_string_list_t),
    pub cef_string_list_copy: unsafe extern "C" fn(list: cef_string_list_t) -> cef_string_list_t,
    pub cef_string_map_alloc: unsafe extern "C" fn() -> cef_string_map_t,
    pub cef_string_map_size: unsafe extern "C" fn(map: cef_string_map_t) -> usize,
    pub cef_string_map_find: unsafe extern "C" fn(
        map: cef_string_map_t,
        key: *const cef_string_t,
        value: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_map_key: unsafe extern "C" fn(
        map: cef_string_map_t,
        index: usize,
        key: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_map_value: unsafe extern "C" fn(
        map: cef_string_map_t,
        index: usize,
        value: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_map_append: unsafe extern "C" fn(
        map: cef_string_map_t,
        key: *const cef_string_t,
        value: *const cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_map_clear: unsafe extern "C" fn(map: cef_string_map_t),
    pub cef_string_map_free: unsafe extern "C" fn(map: cef_string_map_t),
    pub cef_string_multimap_alloc: unsafe extern "C" fn() -> cef_string_multimap_t,
    pub cef_string_multimap_size: unsafe extern "C" fn(map: cef_string_multimap_t) -> usize,
    pub cef_string_multimap_find_count:
        unsafe extern "C" fn(map: cef_string_multimap_t, key: *const cef_string_t) -> usize,
    pub cef_string_multimap_enumerate: unsafe extern "C" fn(
        map: cef_string_multimap_t,
        key: *const cef_string_t,
        value_index: usize,
        value: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_multimap_key: unsafe extern "C" fn(
        map: cef_string_multimap_t,
        index: usize,
        key: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_multimap_value: unsafe extern "C" fn(
        map: cef_string_multimap_t,
        index: usize,
        value: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_multimap_append: unsafe extern "C" fn(
        map: cef_string_multimap_t,
        key: *const cef_string_t,
        value: *const cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_string_multimap_clear: unsafe extern "C" fn(map: cef_string_multimap_t),
    pub cef_string_multimap_free: unsafe extern "C" fn(map: cef_string_multimap_t),
    pub cef_time_to_timet: unsafe extern "C" fn(
        cef_time: *const cef_time_t,
        time: *mut time_t,
    ) -> ::std::os::raw::c_int,
    pub cef_time_from_timet:
        unsafe extern "C" fn(time: time_t, cef_time: *mut cef_time_t) -> ::std::os::raw::c_int,
    pub cef_time_to_doublet:
        unsafe extern "C" fn(cef_time: *const cef_time_t, time: *mut f64) -> ::std::os::raw::c_int,
    pub cef_time_from_doublet:
        unsafe extern "C" fn(time: f64, cef_time: *mut cef_time_t) -> ::std::os::raw::c_int,
    pub cef_time_now: unsafe extern "C" fn(cef_time: *mut cef_time_t) -> ::std::os::raw::c_int,
    pub cef_basetime_now: unsafe extern "C" fn() -> cef_basetime_t,
    pub cef_time_delta: unsafe extern "C" fn(
        cef_time1: *const cef_time_t,
        cef_time2: *const cef_time_t,
        delta: *mut ::std::os::raw::c_longlong,
    ) -> ::std::os::raw::c_int,
    pub cef_time_to_basetime: unsafe extern "C" fn(
        from: *const cef_time_t,
        to: *mut cef_basetime_t,
    ) -> ::std::os::raw::c_int,
    pub cef_time_from_basetime:
        unsafe extern "C" fn(from: cef_basetime_t, to: *mut cef_time_t) -> ::std::os::raw::c_int,
    pub cef_get_xdisplay: unsafe extern "C" fn() -> *mut XDisplay,
    pub cef_value_create: unsafe extern "C" fn() -> *mut cef_value_t,
    pub cef_binary_value_create: unsafe extern "C" fn(
        data: *const ::std::os::raw::c_void,
        data_size: usize,
    ) -> *mut cef_binary_value_t,
    pub cef_dictionary_value_create: unsafe extern "C" fn() -> *mut cef_dictionary_value_t,
    pub cef_list_value_create: unsafe extern "C" fn() -> *mut cef_list_value_t,
    pub cef_image_create: unsafe extern "C" fn() -> *mut cef_image_t,
    pub cef_stream_reader_create_for_file:
        unsafe extern "C" fn(fileName: *const cef_string_t) -> *mut cef_stream_reader_t,
    pub cef_stream_reader_create_for_data: unsafe extern "C" fn(
        data: *mut ::std::os::raw::c_void,
        size: usize,
    ) -> *mut cef_stream_reader_t,
    pub cef_stream_reader_create_for_handler:
        unsafe extern "C" fn(handler: *mut cef_read_handler_t) -> *mut cef_stream_reader_t,
    pub cef_stream_writer_create_for_file:
        unsafe extern "C" fn(fileName: *const cef_string_t) -> *mut cef_stream_writer_t,
    pub cef_stream_writer_create_for_handler:
        unsafe extern "C" fn(handler: *mut cef_write_handler_t) -> *mut cef_stream_writer_t,
    pub cef_drag_data_create: unsafe extern "C" fn() -> *mut cef_drag_data_t,
    pub cef_process_message_create:
        unsafe extern "C" fn(name: *const cef_string_t) -> *mut cef_process_message_t,
    pub cef_request_create: unsafe extern "C" fn() -> *mut cef_request_t,
    pub cef_post_data_create: unsafe extern "C" fn() -> *mut cef_post_data_t,
    pub cef_post_data_element_create: unsafe extern "C" fn() -> *mut cef_post_data_element_t,
    pub cef_cookie_manager_get_global_manager: unsafe extern "C" fn(
        callback: *mut _cef_completion_callback_t,
    )
        -> *mut cef_cookie_manager_t,
    pub cef_media_router_get_global:
        unsafe extern "C" fn(callback: *mut _cef_completion_callback_t) -> *mut cef_media_router_t,
    pub cef_preference_manager_get_chrome_variations_as_switches:
        unsafe extern "C" fn(switches: cef_string_list_t),
    pub cef_preference_manager_get_chrome_variations_as_strings:
        unsafe extern "C" fn(strings: cef_string_list_t),
    pub cef_preference_manager_get_global: unsafe extern "C" fn() -> *mut cef_preference_manager_t,
    pub cef_request_context_get_global_context:
        unsafe extern "C" fn() -> *mut cef_request_context_t,
    pub cef_request_context_create_context: unsafe extern "C" fn(
        settings: *const _cef_request_context_settings_t,
        handler: *mut _cef_request_context_handler_t,
    ) -> *mut cef_request_context_t,
    pub cef_request_context_cef_create_context_shared:
        unsafe extern "C" fn(
            other: *mut cef_request_context_t,
            handler: *mut _cef_request_context_handler_t,
        ) -> *mut cef_request_context_t,
    pub cef_browser_host_create_browser: unsafe extern "C" fn(
        windowInfo: *const cef_window_info_t,
        client: *mut _cef_client_t,
        url: *const cef_string_t,
        settings: *const _cef_browser_settings_t,
        extra_info: *mut _cef_dictionary_value_t,
        request_context: *mut _cef_request_context_t,
    ) -> ::std::os::raw::c_int,
    pub cef_browser_host_create_browser_sync: unsafe extern "C" fn(
        windowInfo: *const cef_window_info_t,
        client: *mut _cef_client_t,
        url: *const cef_string_t,
        settings: *const _cef_browser_settings_t,
        extra_info: *mut _cef_dictionary_value_t,
        request_context: *mut _cef_request_context_t,
    ) -> *mut cef_browser_t,
    pub cef_browser_host_get_browser_by_identifier:
        unsafe extern "C" fn(browser_id: ::std::os::raw::c_int) -> *mut cef_browser_t,
    pub cef_menu_model_create:
        unsafe extern "C" fn(delegate: *mut _cef_menu_model_delegate_t) -> *mut cef_menu_model_t,
    pub cef_print_settings_create: unsafe extern "C" fn() -> *mut cef_print_settings_t,
    pub cef_response_create: unsafe extern "C" fn() -> *mut cef_response_t,
    pub cef_is_cert_status_error:
        unsafe extern "C" fn(status: cef_cert_status_t) -> ::std::os::raw::c_int,
    pub cef_command_line_create: unsafe extern "C" fn() -> *mut cef_command_line_t,
    pub cef_command_line_get_global: unsafe extern "C" fn() -> *mut cef_command_line_t,
    pub cef_task_runner_get_for_current_thread: unsafe extern "C" fn() -> *mut cef_task_runner_t,
    pub cef_task_runner_get_for_thread:
        unsafe extern "C" fn(threadId: cef_thread_id_t) -> *mut cef_task_runner_t,
    pub cef_currently_on: unsafe extern "C" fn(threadId: cef_thread_id_t) -> ::std::os::raw::c_int,
    pub cef_post_task: unsafe extern "C" fn(
        threadId: cef_thread_id_t,
        task: *mut cef_task_t,
    ) -> ::std::os::raw::c_int,
    pub cef_post_delayed_task: unsafe extern "C" fn(
        threadId: cef_thread_id_t,
        task: *mut cef_task_t,
        delay_ms: i64,
    ) -> ::std::os::raw::c_int,
    pub cef_v8_context_get_current_context: unsafe extern "C" fn() -> *mut cef_v8_context_t,
    pub cef_v8_context_get_entered_context: unsafe extern "C" fn() -> *mut cef_v8_context_t,
    pub cef_v8_context_in_context: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_v8_backing_store_create:
        unsafe extern "C" fn(byte_length: usize) -> *mut cef_v8_backing_store_t,
    pub cef_v8_value_create_undefined: unsafe extern "C" fn() -> *mut cef_v8_value_t,
    pub cef_v8_value_create_null: unsafe extern "C" fn() -> *mut cef_v8_value_t,
    pub cef_v8_value_create_bool:
        unsafe extern "C" fn(value: ::std::os::raw::c_int) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_int: unsafe extern "C" fn(value: i32) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_uint: unsafe extern "C" fn(value: u32) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_double: unsafe extern "C" fn(value: f64) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_date: unsafe extern "C" fn(date: cef_basetime_t) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_string:
        unsafe extern "C" fn(value: *const cef_string_t) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_object: unsafe extern "C" fn(
        accessor: *mut cef_v8_accessor_t,
        interceptor: *mut cef_v8_interceptor_t,
    ) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_array:
        unsafe extern "C" fn(length: ::std::os::raw::c_int) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_array_buffer: unsafe extern "C" fn(
        buffer: *mut ::std::os::raw::c_void,
        length: usize,
        release_callback: *mut cef_v8_array_buffer_release_callback_t,
    ) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_array_buffer_with_copy: unsafe extern "C" fn(
        buffer: *mut ::std::os::raw::c_void,
        length: usize,
    )
        -> *mut cef_v8_value_t,
    pub cef_v8_value_create_array_buffer_from_backing_store:
        unsafe extern "C" fn(backing_store: *mut cef_v8_backing_store_t) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_function: unsafe extern "C" fn(
        name: *const cef_string_t,
        handler: *mut cef_v8_handler_t,
    ) -> *mut cef_v8_value_t,
    pub cef_v8_value_create_promise: unsafe extern "C" fn() -> *mut cef_v8_value_t,
    pub cef_v8_stack_trace_get_current:
        unsafe extern "C" fn(frame_limit: ::std::os::raw::c_int) -> *mut cef_v8_stack_trace_t,
    pub cef_register_scheme_handler_factory: unsafe extern "C" fn(
        scheme_name: *const cef_string_t,
        domain_name: *const cef_string_t,
        factory: *mut cef_scheme_handler_factory_t,
    ) -> ::std::os::raw::c_int,
    pub cef_clear_scheme_handler_factories: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_execute_process: unsafe extern "C" fn(
        args: *const cef_main_args_t,
        application: *mut cef_app_t,
        windows_sandbox_info: *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int,
    pub cef_initialize: unsafe extern "C" fn(
        args: *const cef_main_args_t,
        settings: *const _cef_settings_t,
        application: *mut cef_app_t,
        windows_sandbox_info: *mut ::std::os::raw::c_void,
    ) -> ::std::os::raw::c_int,
    pub cef_get_exit_code: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_shutdown: unsafe extern "C" fn(),
    pub cef_do_message_loop_work: unsafe extern "C" fn(),
    pub cef_run_message_loop: unsafe extern "C" fn(),
    pub cef_quit_message_loop: unsafe extern "C" fn(),
    pub cef_set_nestable_tasks_allowed: unsafe extern "C" fn(allowed: ::std::os::raw::c_int),
    pub cef_component_updater_get: unsafe extern "C" fn() -> *mut cef_component_updater_t,
    pub cef_crash_reporting_enabled: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_set_crash_key_value:
        unsafe extern "C" fn(key: *const cef_string_t, value: *const cef_string_t),
    pub cef_create_directory:
        unsafe extern "C" fn(full_path: *const cef_string_t) -> ::std::os::raw::c_int,
    pub cef_get_temp_directory:
        unsafe extern "C" fn(temp_dir: *mut cef_string_t) -> ::std::os::raw::c_int,
    pub cef_create_new_temp_directory: unsafe extern "C" fn(
        prefix: *const cef_string_t,
        new_temp_path: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_create_temp_directory_in_directory: unsafe extern "C" fn(
        base_dir: *const cef_string_t,
        prefix: *const cef_string_t,
        new_dir: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_directory_exists:
        unsafe extern "C" fn(path: *const cef_string_t) -> ::std::os::raw::c_int,
    pub cef_delete_file: unsafe extern "C" fn(
        path: *const cef_string_t,
        recursive: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_zip_directory: unsafe extern "C" fn(
        src_dir: *const cef_string_t,
        dest_file: *const cef_string_t,
        include_hidden_files: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_load_crlsets_file: unsafe extern "C" fn(path: *const cef_string_t),
    pub cef_is_rtl: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_add_cross_origin_whitelist_entry: unsafe extern "C" fn(
        source_origin: *const cef_string_t,
        target_protocol: *const cef_string_t,
        target_domain: *const cef_string_t,
        allow_target_subdomains: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_remove_cross_origin_whitelist_entry: unsafe extern "C" fn(
        source_origin: *const cef_string_t,
        target_protocol: *const cef_string_t,
        target_domain: *const cef_string_t,
        allow_target_subdomains: ::std::os::raw::c_int,
    ) -> ::std::os::raw::c_int,
    pub cef_clear_cross_origin_whitelist: unsafe extern "C" fn() -> ::std::os::raw::c_int,
    pub cef_resolve_url: unsafe extern "C" fn(
        base_url: *const cef_string_t,
        relative_url: *const cef_string_t,
        resolved_url: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_parse_url: unsafe extern "C" fn(
        url: *const cef_string_t,
        parts: *mut _cef_urlparts_t,
    ) -> ::std::os::raw::c_int,
    pub cef_create_url: unsafe extern "C" fn(
        parts: *const _cef_urlparts_t,
        url: *mut cef_string_t,
    ) -> ::std::os::raw::c_int,
    pub cef_format_url_for_security_display:
        unsafe extern "C" fn(origin_url: *const cef_string_t) -> cef_string_userfree_t,
    pub cef_get_mime_type:
        unsafe extern "C" fn(extension: *const cef_string_t) -> cef_string_userfree_t,
    pub cef_get_extensions_for_mime_type:
        unsafe extern "C" fn(mime_type: *const cef_string_t, extensions: cef_string_list_t),
    pub cef_base64_encode: unsafe extern "C" fn(
        data: *const ::std::os::raw::c_void,
        data_size: usize,
    ) -> cef_string_userfree_t,
    pub cef_base64_decode:
        unsafe extern "C" fn(data: *const cef_string_t) -> *mut _cef_binary_value_t,
    pub cef_uriencode: unsafe extern "C" fn(
        text: *const cef_string_t,
        use_plus: ::std::os::raw::c_int,
    ) -> cef_string_userfree_t,
    pub cef_uridecode: unsafe extern "C" fn(
        text: *const cef_string_t,
        convert_to_utf8: ::std::os::raw::c_int,
        unescape_rule: cef_uri_unescape_rule_t,
    ) -> cef_string_userfree_t,
    pub cef_parse_json: unsafe extern "C" fn(
        json_string: *const cef_string_t,
        options: cef_json_parser_options_t,
    ) -> *mut _cef_value_t,
    pub cef_parse_json_buffer: unsafe extern "C" fn(
        json: *const ::std::os::raw::c_void,
        json_size: usize,
        options: cef_json_parser_options_t,
    ) -> *mut _cef_value_t,
    pub cef_parse_jsonand_return_error: unsafe extern "C" fn(
        json_string: *const cef_string_t,
        options: cef_json_parser_options_t,
        error_msg_out: *mut cef_string_t,
    ) -> *mut _cef_value_t,
    pub cef_write_json: unsafe extern "C" fn(
        node: *mut _cef_value_t,
        options: cef_json_writer_options_t,
    ) -> cef_string_userfree_t,
    pub cef_get_path:
        unsafe extern "C" fn(key: cef_path_key_t, path: *mut cef_string_t) -> ::std::os::raw::c_int,
    pub cef_launch_process:
        unsafe extern "C" fn(command_line: *mut _cef_command_line_t) -> ::std::os::raw::c_int,
    pub cef_resource_bundle_get_global: unsafe extern "C" fn() -> *mut cef_resource_bundle_t,
    pub cef_server_create: unsafe extern "C" fn(
        address: *const cef_string_t,
        port: u16,
        backlog: ::std::os::raw::c_int,
        handler: *mut _cef_server_handler_t,
    ),
    pub cef_shared_process_message_builder_create:
        unsafe extern "C" fn(
            name: *const cef_string_t,
            byte_size: usize,
        ) -> *mut cef_shared_process_message_builder_t,
    pub cef_task_manager_get: unsafe extern "C" fn() -> *mut cef_task_manager_t,
    pub cef_get_current_platform_thread_id: unsafe extern "C" fn() -> cef_platform_thread_id_t,
    pub cef_get_current_platform_thread_handle:
        unsafe extern "C" fn() -> cef_platform_thread_handle_t,
    pub cef_thread_create: unsafe extern "C" fn(
        display_name: *const cef_string_t,
        priority: cef_thread_priority_t,
        message_loop_type: cef_message_loop_type_t,
        stoppable: ::std::os::raw::c_int,
        com_init_mode: cef_com_init_mode_t,
    ) -> *mut cef_thread_t,
    pub cef_begin_tracing: unsafe extern "C" fn(
        categories: *const cef_string_t,
        callback: *mut _cef_completion_callback_t,
    ) -> ::std::os::raw::c_int,
    pub cef_end_tracing: unsafe extern "C" fn(
        tracing_file: *const cef_string_t,
        callback: *mut cef_end_tracing_callback_t,
    ) -> ::std::os::raw::c_int,
    pub cef_now_from_system_trace_time: unsafe extern "C" fn() -> i64,
    pub cef_urlrequest_create: unsafe extern "C" fn(
        request: *mut _cef_request_t,
        client: *mut _cef_urlrequest_client_t,
        request_context: *mut _cef_request_context_t,
    ) -> *mut cef_urlrequest_t,
    pub cef_waitable_event_create: unsafe extern "C" fn(
        automatic_reset: ::std::os::raw::c_int,
        initially_signaled: ::std::os::raw::c_int,
    ) -> *mut cef_waitable_event_t,
    pub cef_xml_reader_create: unsafe extern "C" fn(
        stream: *mut _cef_stream_reader_t,
        encodingType: cef_xml_encoding_type_t,
        URI: *const cef_string_t,
    ) -> *mut cef_xml_reader_t,
    pub cef_zip_reader_create:
        unsafe extern "C" fn(stream: *mut _cef_stream_reader_t) -> *mut cef_zip_reader_t,
    pub cef_browser_view_create: unsafe extern "C" fn(
        client: *mut _cef_client_t,
        url: *const cef_string_t,
        settings: *const _cef_browser_settings_t,
        extra_info: *mut _cef_dictionary_value_t,
        request_context: *mut _cef_request_context_t,
        delegate: *mut _cef_browser_view_delegate_t,
    ) -> *mut cef_browser_view_t,
    pub cef_browser_view_get_for_browser:
        unsafe extern "C" fn(browser: *mut _cef_browser_t) -> *mut cef_browser_view_t,
    pub cef_display_get_primary: unsafe extern "C" fn() -> *mut cef_display_t,
    pub cef_display_get_nearest_point: unsafe extern "C" fn(
        point: *const cef_point_t,
        input_pixel_coords: ::std::os::raw::c_int,
    ) -> *mut cef_display_t,
    pub cef_display_get_matching_bounds: unsafe extern "C" fn(
        bounds: *const cef_rect_t,
        input_pixel_coords: ::std::os::raw::c_int,
    ) -> *mut cef_display_t,
    pub cef_display_get_count: unsafe extern "C" fn() -> usize,
    pub cef_display_get_alls:
        unsafe extern "C" fn(displaysCount: *mut usize, displays: *mut *mut cef_display_t),
    pub cef_display_convert_screen_point_to_pixels:
        unsafe extern "C" fn(point: *const cef_point_t) -> cef_point_t,
    pub cef_display_convert_screen_point_from_pixels:
        unsafe extern "C" fn(point: *const cef_point_t) -> cef_point_t,
    pub cef_display_convert_screen_rect_to_pixels:
        unsafe extern "C" fn(rect: *const cef_rect_t) -> cef_rect_t,
    pub cef_display_convert_screen_rect_from_pixels:
        unsafe extern "C" fn(rect: *const cef_rect_t) -> cef_rect_t,
    pub cef_label_button_create: unsafe extern "C" fn(
        delegate: *mut _cef_button_delegate_t,
        text: *const cef_string_t,
    ) -> *mut cef_label_button_t,
    pub cef_menu_button_create: unsafe extern "C" fn(
        delegate: *mut _cef_menu_button_delegate_t,
        text: *const cef_string_t,
    ) -> *mut cef_menu_button_t,
    pub cef_panel_create:
        unsafe extern "C" fn(delegate: *mut _cef_panel_delegate_t) -> *mut cef_panel_t,
    pub cef_scroll_view_create:
        unsafe extern "C" fn(delegate: *mut _cef_view_delegate_t) -> *mut cef_scroll_view_t,
    pub cef_textfield_create:
        unsafe extern "C" fn(delegate: *mut _cef_textfield_delegate_t) -> *mut cef_textfield_t,
    pub cef_window_create_top_level:
        unsafe extern "C" fn(delegate: *mut _cef_window_delegate_t) -> *mut cef_window_t,
    pub cef_id_for_pack_resource_name:
        unsafe extern "C" fn(name: *const ::std::os::raw::c_char) -> ::std::os::raw::c_int,
    pub cef_id_for_pack_string_name:
        unsafe extern "C" fn(name: *const ::std::os::raw::c_char) -> ::std::os::raw::c_int,
    pub cef_id_for_command_id_name:
        unsafe extern "C" fn(name: *const ::std::os::raw::c_char) -> ::std::os::raw::c_int,
}
impl Functions {
    pub(crate) unsafe fn load(library: &::libloading::Library) -> Result<Self, super::LoadError> {
        Ok(Self {
            cef_api_hash: super::function(library, "cef_api_hash\0")?,
            cef_api_version: super::function(library, "cef_api_version\0")?,
            cef_string_wide_set: super::function(library, "cef_string_wide_set\0")?,
            cef_string_utf8_set: super::function(library, "cef_string_utf8_set\0")?,
            cef_string_utf16_set: super::function(library, "cef_string_utf16_set\0")?,
            cef_string_wide_clear: super::function(library, "cef_string_wide_clear\0")?,
            cef_string_utf8_clear: super::function(library, "cef_string_utf8_clear\0")?,
            cef_string_utf16_clear: super::function(library, "cef_string_utf16_clear\0")?,
            cef_string_wide_cmp: super::function(library, "cef_string_wide_cmp\0")?,
            cef_string_utf8_cmp: super::function(library, "cef_string_utf8_cmp\0")?,
            cef_string_utf16_cmp: super::function(library, "cef_string_utf16_cmp\0")?,
            cef_string_wide_to_utf8: super::function(library, "cef_string_wide_to_utf8\0")?,
            cef_string_utf8_to_wide: super::function(library, "cef_string_utf8_to_wide\0")?,
            cef_string_wide_to_utf16: super::function(library, "cef_string_wide_to_utf16\0")?,
            cef_string_utf16_to_wide: super::function(library, "cef_string_utf16_to_wide\0")?,
            cef_string_utf8_to_utf16: super::function(library, "cef_string_utf8_to_utf16\0")?,
            cef_string_utf16_to_utf8: super::function(library, "cef_string_utf16_to_utf8\0")?,
            cef_string_ascii_to_wide: super::function(library, "cef_string_ascii_to_wide\0")?,
            cef_string_ascii_to_utf16: super::function(library, "cef_string_ascii_to_utf16\0")?,
            cef_string_userfree_wide_alloc: super::function(
                library,
                "cef_string_userfree_wide_alloc\0",
            )?,
            cef_string_userfree_utf8_alloc: super::function(
                library,
                "cef_string_userfree_utf8_alloc\0",
            )?,
            cef_string_userfree_utf16_alloc: super::function(
                library,
                "cef_string_userfree_utf16_alloc\0",
            )?,
            cef_string_userfree_wide_free: super::function(
                library,
                "cef_string_userfree_wide_free\0",
            )?,
            cef_string_userfree_utf8_free: super::function(
                library,
                "cef_string_userfree_utf8_free\0",
            )?,
            cef_string_userfree_utf16_free: super::function(
                library,
                "cef_string_userfree_utf16_free\0",
            )?,
            cef_string_utf16_to_lower: super::function(library, "cef_string_utf16_to_lower\0")?,
            cef_string_utf16_to_upper: super::function(library, "cef_string_utf16_to_upper\0")?,
            cef_string_list_alloc: super::function(library, "cef_string_list_alloc\0")?,
            cef_string_list_size: super::function(library, "cef_string_list_size\0")?,
            cef_string_list_value: super::function(library, "cef_string_list_value\0")?,
            cef_string_list_append: super::function(library, "cef_string_list_append\0")?,
            cef_string_list_clear: super::function(library, "cef_string_list_clear\0")?,
            cef_string_list_free: super::function(library, "cef_string_list_free\0")?,
            cef_string_list_copy: super::function(library, "cef_string_list_copy\0")?,
            cef_string_map_alloc: super::function(library, "cef_string_map_alloc\0")?,
            cef_string_map_size: super::function(library, "cef_string_map_size\0")?,
            cef_string_map_find: super::function(library, "cef_string_map_find\0")?,
            cef_string_map_key: super::function(library, "cef_string_map_key\0")?,
            cef_string_map_value: super::function(library, "cef_string_map_value\0")?,
            cef_string_map_append: super::function(library, "cef_string_map_append\0")?,
            cef_string_map_clear: super::function(library, "cef_string_map_clear\0")?,
            cef_string_map_free: super::function(library, "cef_string_map_free\0")?,
            cef_string_multimap_alloc: super::function(library, "cef_string_multimap_alloc\0")?,
            cef_string_multimap_size: super::function(library, "cef_string_multimap_size\0")?,
            cef_string_multimap_find_count: super::function(
                library,
                "cef_string_multimap_find_count\0",
            )?,
            cef_string_multimap_enumerate: super::function(
                library,
                "cef_string_multimap_enumerate\0",
            )?,
            cef_string_multimap_key: super::function(library, "cef_string_multimap_key\0")?,
            cef_string_multimap_value: super::function(library, "cef_string_multimap_value\0")?,
            cef_string_multimap_append: super::function(library, "cef_string_multimap_append\0")?,
            cef_string_multimap_clear: super::function(library, "cef_string_multimap_clear\0")?,
            cef_string_multimap_free: super::function(library, "cef_string_multimap_free\0")?,
            cef_time_to_timet: super::function(library, "cef_time_to_timet\0")?,
            cef_time_from_timet: super::function(library, "cef_time_from_timet\0")?,
            cef_time_to_doublet: super::function(library, "cef_time_to_doublet\0")?,
            cef_time_from_doublet: super::function(library, "cef_time_from_doublet\0")?,
            cef_time_now: super::function(library, "cef_time_now\0")?,
            cef_basetime_now: super::function(library, "cef_basetime_now\0")?,
            cef_time_delta: super::function(library, "cef_time_delta\0")?,
            cef_time_to_basetime: super::function(library, "cef_time_to_basetime\0")?,
            cef_time_from_basetime: super::function(library, "cef_time_from_basetime\0")?,
            cef_get_xdisplay: super::function(library, "cef_get_xdisplay\0")?,
            cef_value_create: super::function(library, "cef_value_create\0")?,
            cef_binary_value_create: super::function(library, "cef_binary_value_create\0")?,
            cef_dictionary_value_create: super::function(library, "cef_dictionary_value_create\0")?,
            cef_list_value_create: super::function(library, "cef_list_value_create\0")?,
            cef_image_create: super::function(library, "cef_image_create\0")?,
            cef_stream_reader_create_for_file: super::function(
                library,
                "cef_stream_reader_create_for_file\0",
            )?,
            cef_stream_reader_create_for_data: super::function(
                library,
                "cef_stream_reader_create_for_data\0",
            )?,
            cef_stream_reader_create_for_handler: super::function(
                library,
                "cef_stream_reader_create_for_handler\0",
            )?,
            cef_stream_writer_create_for_file: super::function(
                library,
                "cef_stream_writer_create_for_file\0",
            )?,
            cef_stream_writer_create_for_handler: super::function(
                library,
                "cef_stream_writer_create_for_handler\0",
            )?,
            cef_drag_data_create: super::function(library, "cef_drag_data_create\0")?,
            cef_process_message_create: super::function(library, "cef_process_message_create\0")?,
            cef_request_create: super::function(library, "cef_request_create\0")?,
            cef_post_data_create: super::function(library, "cef_post_data_create\0")?,
            cef_post_data_element_create: super::function(
                library,
                "cef_post_data_element_create\0",
            )?,
            cef_cookie_manager_get_global_manager: super::function(
                library,
                "cef_cookie_manager_get_global_manager\0",
            )?,
            cef_media_router_get_global: super::function(library, "cef_media_router_get_global\0")?,
            cef_preference_manager_get_chrome_variations_as_switches: super::function(
                library,
                "cef_preference_manager_get_chrome_variations_as_switches\0",
            )?,
            cef_preference_manager_get_chrome_variations_as_strings: super::function(
                library,
                "cef_preference_manager_get_chrome_variations_as_strings\0",
            )?,
            cef_preference_manager_get_global: super::function(
                library,
                "cef_preference_manager_get_global\0",
            )?,
            cef_request_context_get_global_context: super::function(
                library,
                "cef_request_context_get_global_context\0",
            )?,
            cef_request_context_create_context: super::function(
                library,
                "cef_request_context_create_context\0",
            )?,
            cef_request_context_cef_create_context_shared: super::function(
                library,
                "cef_request_context_cef_create_context_shared\0",
            )?,
            cef_browser_host_create_browser: super::function(
                library,
                "cef_browser_host_create_browser\0",
            )?,
            cef_browser_host_create_browser_sync: super::function(
                library,
                "cef_browser_host_create_browser_sync\0",
            )?,
            cef_browser_host_get_browser_by_identifier: super::function(
                library,
                "cef_browser_host_get_browser_by_identifier\0",
            )?,
            cef_menu_model_create: super::function(library, "cef_menu_model_create\0")?,
            cef_print_settings_create: super::function(library, "cef_print_settings_create\0")?,
            cef_response_create: super::function(library, "cef_response_create\0")?,
            cef_is_cert_status_error: super::function(library, "cef_is_cert_status_error\0")?,
            cef_command_line_create: super::function(library, "cef_command_line_create\0")?,
            cef_command_line_get_global: super::function(library, "cef_command_line_get_global\0")?,
            cef_task_runner_get_for_current_thread: super::function(
                library,
                "cef_task_runner_get_for_current_thread\0",
            )?,
            cef_task_runner_get_for_thread: super::function(
                library,
                "cef_task_runner_get_for_thread\0",
            )?,
            cef_currently_on: super::function(library, "cef_currently_on\0")?,
            cef_post_task: super::function(library, "cef_post_task\0")?,
            cef_post_delayed_task: super::function(library, "cef_post_delayed_task\0")?,
            cef_v8_context_get_current_context: super::function(
                library,
                "cef_v8_context_get_current_context\0",
            )?,
            cef_v8_context_get_entered_context: super::function(
                library,
                "cef_v8_context_get_entered_context\0",
            )?,
            cef_v8_context_in_context: super::function(library, "cef_v8_context_in_context\0")?,
            cef_v8_backing_store_create: super::function(library, "cef_v8_backing_store_create\0")?,
            cef_v8_value_create_undefined: super::function(
                library,
                "cef_v8_value_create_undefined\0",
            )?,
            cef_v8_value_create_null: super::function(library, "cef_v8_value_create_null\0")?,
            cef_v8_value_create_bool: super::function(library, "cef_v8_value_create_bool\0")?,
            cef_v8_value_create_int: super::function(library, "cef_v8_value_create_int\0")?,
            cef_v8_value_create_uint: super::function(library, "cef_v8_value_create_uint\0")?,
            cef_v8_value_create_double: super::function(library, "cef_v8_value_create_double\0")?,
            cef_v8_value_create_date: super::function(library, "cef_v8_value_create_date\0")?,
            cef_v8_value_create_string: super::function(library, "cef_v8_value_create_string\0")?,
            cef_v8_value_create_object: super::function(library, "cef_v8_value_create_object\0")?,
            cef_v8_value_create_array: super::function(library, "cef_v8_value_create_array\0")?,
            cef_v8_value_create_array_buffer: super::function(
                library,
                "cef_v8_value_create_array_buffer\0",
            )?,
            cef_v8_value_create_array_buffer_with_copy: super::function(
                library,
                "cef_v8_value_create_array_buffer_with_copy\0",
            )?,
            cef_v8_value_create_array_buffer_from_backing_store: super::function(
                library,
                "cef_v8_value_create_array_buffer_from_backing_store\0",
            )?,
            cef_v8_value_create_function: super::function(
                library,
                "cef_v8_value_create_function\0",
            )?,
            cef_v8_value_create_promise: super::function(library, "cef_v8_value_create_promise\0")?,
            cef_v8_stack_trace_get_current: super::function(
                library,
                "cef_v8_stack_trace_get_current\0",
            )?,
            cef_register_scheme_handler_factory: super::function(
                library,
                "cef_register_scheme_handler_factory\0",
            )?,
            cef_clear_scheme_handler_factories: super::function(
                library,
                "cef_clear_scheme_handler_factories\0",
            )?,
            cef_execute_process: super::function(library, "cef_execute_process\0")?,
            cef_initialize: super::function(library, "cef_initialize\0")?,
            cef_get_exit_code: super::function(library, "cef_get_exit_code\0")?,
            cef_shutdown: super::function(library, "cef_shutdown\0")?,
            cef_do_message_loop_work: super::function(library, "cef_do_message_loop_work\0")?,
            cef_run_message_loop: super::function(library, "cef_run_message_loop\0")?,
            cef_quit_message_loop: super::function(library, "cef_quit_message_loop\0")?,
            cef_set_nestable_tasks_allowed: super::function(
                library,
                "cef_set_nestable_tasks_allowed\0",
            )?,
            cef_component_updater_get: super::function(library, "cef_component_updater_get\0")?,
            cef_crash_reporting_enabled: super::function(library, "cef_crash_reporting_enabled\0")?,
            cef_set_crash_key_value: super::function(library, "cef_set_crash_key_value\0")?,
            cef_create_directory: super::function(library, "cef_create_directory\0")?,
            cef_get_temp_directory: super::function(library, "cef_get_temp_directory\0")?,
            cef_create_new_temp_directory: super::function(
                library,
                "cef_create_new_temp_directory\0",
            )?,
            cef_create_temp_directory_in_directory: super::function(
                library,
                "cef_create_temp_directory_in_directory\0",
            )?,
            cef_directory_exists: super::function(library, "cef_directory_exists\0")?,
            cef_delete_file: super::function(library, "cef_delete_file\0")?,
            cef_zip_directory: super::function(library, "cef_zip_directory\0")?,
            cef_load_crlsets_file: super::function(library, "cef_load_crlsets_file\0")?,
            cef_is_rtl: super::function(library, "cef_is_rtl\0")?,
            cef_add_cross_origin_whitelist_entry: super::function(
                library,
                "cef_add_cross_origin_whitelist_entry\0",
            )?,
            cef_remove_cross_origin_whitelist_entry: super::function(
                library,
                "cef_remove_cross_origin_whitelist_entry\0",
            )?,
            cef_clear_cross_origin_whitelist: super::function(
                library,
                "cef_clear_cross_origin_whitelist\0",
            )?,
            cef_resolve_url: super::function(library, "cef_resolve_url\0")?,
            cef_parse_url: super::function(library, "cef_parse_url\0")?,
            cef_create_url: super::function(library, "cef_create_url\0")?,
            cef_format_url_for_security_display: super::function(
                library,
                "cef_format_url_for_security_display\0",
            )?,
            cef_get_mime_type: super::function(library, "cef_get_mime_type\0")?,
            cef_get_extensions_for_mime_type: super::function(
                library,
                "cef_get_extensions_for_mime_type\0",
            )?,
            cef_base64_encode: super::function(library, "cef_base64_encode\0")?,
            cef_base64_decode: super::function(library, "cef_base64_decode\0")?,
            cef_uriencode: super::function(library, "cef_uriencode\0")?,
            cef_uridecode: super::function(library, "cef_uridecode\0")?,
            cef_parse_json: super::function(library, "cef_parse_json\0")?,
            cef_parse_json_buffer: super::function(library, "cef_parse_json_buffer\0")?,
            cef_parse_jsonand_return_error: super::function(
                library,
                "cef_parse_jsonand_return_error\0",
            )?,
            cef_write_json: super::function(library, "cef_write_json\0")?,
            cef_get_path: super::function(library, "cef_get_path\0")?,
            cef_launch_process: super::function(library, "cef_launch_process\0")?,
            cef_resource_bundle_get_global: super::function(
                library,
                "cef_resource_bundle_get_global\0",
            )?,
            cef_server_create: super::function(library, "cef_server_create\0")?,
            cef_shared_process_message_builder_create: super::function(
                library,
                "cef_shared_process_message_builder_create\0",
            )?,
            cef_task_manager_get: super::function(library, "cef_task_manager_get\0")?,
            cef_get_current_platform_thread_id: super::function(
                library,
                "cef_get_current_platform_thread_id\0",
            )?,
            cef_get_current_platform_thread_handle: super::function(
                library,
                "cef_get_current_platform_thread_handle\0",
            )?,
            cef_thread_create: super::function(library, "cef_thread_create\0")?,
            cef_begin_tracing: super::function(library, "cef_begin_tracing\0")?,
            cef_end_tracing: super::function(library, "cef_end_tracing\0")?,
            cef_now_from_system_trace_time: super::function(
                library,
                "cef_now_from_system_trace_time\0",
            )?,
            cef_urlrequest_create: super::function(library, "cef_urlrequest_create\0")?,
            cef_waitable_event_create: super::function(library, "cef_waitable_event_create\0")?,
            cef_xml_reader_create: super::function(library, "cef_xml_reader_create\0")?,
            cef_zip_reader_create: super::function(library, "cef_zip_reader_create\0")?,
            cef_browser_view_create: super::function(library, "cef_browser_view_create\0")?,
            cef_browser_view_get_for_browser: super::function(
                library,
                "cef_browser_view_get_for_browser\0",
            )?,
            cef_display_get_primary: super::function(library, "cef_display_get_primary\0")?,
            cef_display_get_nearest_point: super::function(
                library,
                "cef_display_get_nearest_point\0",
            )?,
            cef_display_get_matching_bounds: super::function(
                library,
                "cef_display_get_matching_bounds\0",
            )?,
            cef_display_get_count: super::function(library, "cef_display_get_count\0")?,
            cef_display_get_alls: super::function(library, "cef_display_get_alls\0")?,
            cef_display_convert_screen_point_to_pixels: super::function(
                library,
                "cef_display_convert_screen_point_to_pixels\0",
            )?,
            cef_display_convert_screen_point_from_pixels: super::function(
                library,
                "cef_display_convert_screen_point_from_pixels\0",
            )?,
            cef_display_convert_screen_rect_to_pixels: super::function(
                library,
                "cef_display_convert_screen_rect_to_pixels\0",
            )?,
            cef_display_convert_screen_rect_from_pixels: super::function(
                library,
                "cef_display_convert_screen_rect_from_pixels\0",
            )?,
            cef_label_button_create: super::function(library, "cef_label_button_create\0")?,
            cef_menu_button_create: super::function(library, "cef_menu_button_create\0")?,
            cef_panel_create: super::function(library, "cef_panel_create\0")?,
            cef_scroll_view_create: super::function(library, "cef_scroll_view_create\0")?,
            cef_textfield_create: super::function(library, "cef_textfield_create\0")?,
            cef_window_create_top_level: super::function(library, "cef_window_create_top_level\0")?,
            cef_id_for_pack_resource_name: super::function(
                library,
                "cef_id_for_pack_resource_name\0",
            )?,
            cef_id_for_pack_string_name: super::function(library, "cef_id_for_pack_string_name\0")?,
            cef_id_for_command_id_name: super::function(library, "cef_id_for_command_id_name\0")?,
        })
    }
}
#[doc = "\n Configures the CEF API version and returns API hashes for the libcef\n library. The returned string is owned by the library and should not be\n freed. The |version| parameter should be CEF_API_VERSION and any changes to\n this value will be ignored after the first call to this method. The |entry|\n parameter describes which hash value will be returned:\n\n 0 - CEF_API_HASH_PLATFORM\n 1 - CEF_API_HASH_UNIVERSAL (deprecated, same as CEF_API_HASH_PLATFORM)\n 2 - CEF_COMMIT_HASH (from cef_version.h)\n 3 - CEF_SANDBOX_COMPAT_HASH (from cef_version.h, Windows only)\n"]
#[inline]
pub unsafe extern "C" fn cef_api_hash(
    version: ::std::os::raw::c_int,
    entry: ::std::os::raw::c_int,
) -> *const ::std::os::raw::c_char {
    (super::functions().cef_api_hash)(version, entry)
}
#[doc = "\n Returns the CEF API version that was configured by the first call to\n cef_api_hash().\n"]
#[inline]
pub unsafe extern "C" fn cef_api_version() -> ::std::os::raw::c_int {
    (super::functions().cef_api_version)()
}
#[doc = "\n These functions set string values. If |copy| is true (1) the value will be\n copied instead of referenced. It is up to the user to properly manage\n the lifespan of references.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_wide_set(
    src: *const wchar_t,
    src_len: usize,
    output: *mut cef_string_wide_t,
    copy: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_wide_set)(src, src_len, output, copy)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf8_set(
    src: *const ::std::os::raw::c_char,
    src_len: usize,
    output: *mut cef_string_utf8_t,
    copy: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf8_set)(src, src_len, output, copy)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf16_set(
    src: *const char16_t,
    src_len: usize,
    output: *mut cef_string_utf16_t,
    copy: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf16_set)(src, src_len, output, copy)
}
#[doc = "\n These functions clear string values. The structure itself is not freed.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_wide_clear(str_: *mut cef_string_wide_t) {
    (super::functions().cef_string_wide_clear)(str_)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf8_clear(str_: *mut cef_string_utf8_t) {
    (super::functions().cef_string_utf8_clear)(str_)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf16_clear(str_: *mut cef_string_utf16_t) {
    (super::functions().cef_string_utf16_clear)(str_)
}
#[doc = "\n These functions compare two string values with the same results as strcmp().\n"]
#[inline]
pub unsafe extern "C" fn cef_string_wide_cmp(
    str1: *const cef_string_wide_t,
    str2: *const cef_string_wide_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_wide_cmp)(str1, str2)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf8_cmp(
    str1: *const cef_string_utf8_t,
    str2: *const cef_string_utf8_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf8_cmp)(str1, str2)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf16_cmp(
    str1: *const cef_string_utf16_t,
    str2: *const cef_string_utf16_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf16_cmp)(str1, str2)
}
#[doc = "\n These functions convert between UTF-8, -16, and -32 strings. They are\n potentially slow so unnecessary conversions should be avoided. The best\n possible result will always be written to |output| with the boolean return\n value indicating whether the conversion is 100% valid.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_wide_to_utf8(
    src: *const wchar_t,
    src_len: usize,
    output: *mut cef_string_utf8_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_wide_to_utf8)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf8_to_wide(
    src: *const ::std::os::raw::c_char,
    src_len: usize,
    output: *mut cef_string_wide_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf8_to_wide)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_wide_to_utf16(
    src: *const wchar_t,
    src_len: usize,
    output: *mut cef_string_utf16_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_wide_to_utf16)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf16_to_wide(
    src: *const char16_t,
    src_len: usize,
    output: *mut cef_string_wide_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf16_to_wide)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf8_to_utf16(
    src: *const ::std::os::raw::c_char,
    src_len: usize,
    output: *mut cef_string_utf16_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf8_to_utf16)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf16_to_utf8(
    src: *const char16_t,
    src_len: usize,
    output: *mut cef_string_utf8_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf16_to_utf8)(src, src_len, output)
}
#[doc = "\n These functions convert an ASCII string, typically a hardcoded constant, to\n a Wide/UTF16 string. Use instead of the UTF8 conversion routines if you know\n the string is ASCII.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_ascii_to_wide(
    src: *const ::std::os::raw::c_char,
    src_len: usize,
    output: *mut cef_string_wide_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_ascii_to_wide)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_ascii_to_utf16(
    src: *const ::std::os::raw::c_char,
    src_len: usize,
    output: *mut cef_string_utf16_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_ascii_to_utf16)(src, src_len, output)
}
#[doc = "\n These functions allocate a new string structure. They must be freed by\n calling the associated free function.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_userfree_wide_alloc() -> cef_string_userfree_wide_t {
    (super::functions().cef_string_userfree_wide_alloc)()
}
#[inline]
pub unsafe extern "C" fn cef_string_userfree_utf8_alloc() -> cef_string_userfree_utf8_t {
    (super::functions().cef_string_userfree_utf8_alloc)()
}
#[inline]
pub unsafe extern "C" fn cef_string_userfree_utf16_alloc() -> cef_string_userfree_utf16_t {
    (super::functions().cef_string_userfree_utf16_alloc)()
}
#[doc = "\n These functions free the string structure allocated by the associated\n alloc function. Any string contents will first be cleared.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_userfree_wide_free(str_: cef_string_userfree_wide_t) {
    (super::functions().cef_string_userfree_wide_free)(str_)
}
#[inline]
pub unsafe extern "C" fn cef_string_userfree_utf8_free(str_: cef_string_userfree_utf8_t) {
    (super::functions().cef_string_userfree_utf8_free)(str_)
}
#[inline]
pub unsafe extern "C" fn cef_string_userfree_utf16_free(str_: cef_string_userfree_utf16_t) {
    (super::functions().cef_string_userfree_utf16_free)(str_)
}
#[doc = "\n These functions convert utf16 string case using the current ICU locale. This\n may change the length of the string in some cases.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_utf16_to_lower(
    src: *const char16_t,
    src_len: usize,
    output: *mut cef_string_utf16_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf16_to_lower)(src, src_len, output)
}
#[inline]
pub unsafe extern "C" fn cef_string_utf16_to_upper(
    src: *const char16_t,
    src_len: usize,
    output: *mut cef_string_utf16_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_utf16_to_upper)(src, src_len, output)
}
#[doc = "\n Allocate a new string map.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_alloc() -> cef_string_list_t {
    (super::functions().cef_string_list_alloc)()
}
#[doc = "\n Return the number of elements in the string list.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_size(list: cef_string_list_t) -> usize {
    (super::functions().cef_string_list_size)(list)
}
#[doc = "\n Retrieve the value at the specified zero-based string list index. Returns\n true (1) if the value was successfully retrieved.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_value(
    list: cef_string_list_t,
    index: usize,
    value: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_list_value)(list, index, value)
}
#[doc = "\n Append a new value at the end of the string list.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_append(
    list: cef_string_list_t,
    value: *const cef_string_t,
) {
    (super::functions().cef_string_list_append)(list, value)
}
#[doc = "\n Clear the string list.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_clear(list: cef_string_list_t) {
    (super::functions().cef_string_list_clear)(list)
}
#[doc = "\n Free the string list.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_free(list: cef_string_list_t) {
    (super::functions().cef_string_list_free)(list)
}
#[doc = "\n Creates a copy of an existing string list.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_list_copy(list: cef_string_list_t) -> cef_string_list_t {
    (super::functions().cef_string_list_copy)(list)
}
#[doc = "\n Allocate a new string map.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_alloc() -> cef_string_map_t {
    (super::functions().cef_string_map_alloc)()
}
#[doc = "\n Return the number of elements in the string map.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_size(map: cef_string_map_t) -> usize {
    (super::functions().cef_string_map_size)(map)
}
#[doc = "\n Return the value assigned to the specified key.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_find(
    map: cef_string_map_t,
    key: *const cef_string_t,
    value: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_map_find)(map, key, value)
}
#[doc = "\n Return the key at the specified zero-based string map index.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_key(
    map: cef_string_map_t,
    index: usize,
    key: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_map_key)(map, index, key)
}
#[doc = "\n Return the value at the specified zero-based string map index.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_value(
    map: cef_string_map_t,
    index: usize,
    value: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_map_value)(map, index, value)
}
#[doc = "\n Append a new key/value pair at the end of the string map. If the key exists,\n overwrite the existing value with a new value w/o changing the pair order.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_append(
    map: cef_string_map_t,
    key: *const cef_string_t,
    value: *const cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_map_append)(map, key, value)
}
#[doc = "\n Clear the string map.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_clear(map: cef_string_map_t) {
    (super::functions().cef_string_map_clear)(map)
}
#[doc = "\n Free the string map.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_map_free(map: cef_string_map_t) {
    (super::functions().cef_string_map_free)(map)
}
#[doc = "\n Allocate a new string multimap.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_alloc() -> cef_string_multimap_t {
    (super::functions().cef_string_multimap_alloc)()
}
#[doc = "\n Return the number of elements in the string multimap.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_size(map: cef_string_multimap_t) -> usize {
    (super::functions().cef_string_multimap_size)(map)
}
#[doc = "\n Return the number of values with the specified key.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_find_count(
    map: cef_string_multimap_t,
    key: *const cef_string_t,
) -> usize {
    (super::functions().cef_string_multimap_find_count)(map, key)
}
#[doc = "\n Return the value_index-th value with the specified key.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_enumerate(
    map: cef_string_multimap_t,
    key: *const cef_string_t,
    value_index: usize,
    value: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_multimap_enumerate)(map, key, value_index, value)
}
#[doc = "\n Return the key at the specified zero-based string multimap index.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_key(
    map: cef_string_multimap_t,
    index: usize,
    key: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_multimap_key)(map, index, key)
}
#[doc = "\n Return the value at the specified zero-based string multimap index.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_value(
    map: cef_string_multimap_t,
    index: usize,
    value: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_multimap_value)(map, index, value)
}
#[doc = "\n Append a new key/value pair at the end of the string multimap.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_append(
    map: cef_string_multimap_t,
    key: *const cef_string_t,
    value: *const cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_string_multimap_append)(map, key, value)
}
#[doc = "\n Clear the string multimap.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_clear(map: cef_string_multimap_t) {
    (super::functions().cef_string_multimap_clear)(map)
}
#[doc = "\n Free the string multimap.\n"]
#[inline]
pub unsafe extern "C" fn cef_string_multimap_free(map: cef_string_multimap_t) {
    (super::functions().cef_string_multimap_free)(map)
}
#[doc = "\n Converts cef_time_t to/from time_t. Returns true (1) on success and false\n (0) on failure.\n"]
#[inline]
pub unsafe extern "C" fn cef_time_to_timet(
    cef_time: *const cef_time_t,
    time: *mut time_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_to_timet)(cef_time, time)
}
#[inline]
pub unsafe extern "C" fn cef_time_from_timet(
    time: time_t,
    cef_time: *mut cef_time_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_from_timet)(time, cef_time)
}
#[doc = "\n Converts cef_time_t to/from a double which is the number of seconds since\n epoch (Jan 1, 1970). Webkit uses this format to represent time. A value of 0\n means \"not initialized\". Returns true (1) on success and false (0) on\n failure.\n"]
#[inline]
pub unsafe extern "C" fn cef_time_to_doublet(
    cef_time: *const cef_time_t,
    time: *mut f64,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_to_doublet)(cef_time, time)
}
#[inline]
pub unsafe extern "C" fn cef_time_from_doublet(
    time: f64,
    cef_time: *mut cef_time_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_from_doublet)(time, cef_time)
}
#[doc = "\n Retrieve the current system time. Returns true (1) on success and false (0)\n on failure.\n"]
#[inline]
pub unsafe extern "C" fn cef_time_now(cef_time: *mut cef_time_t) -> ::std::os::raw::c_int {
    (super::functions().cef_time_now)(cef_time)
}
#[doc = "\n Retrieve the current system time.\n"]
#[inline]
pub unsafe extern "C" fn cef_basetime_now() -> cef_basetime_t {
    (super::functions().cef_basetime_now)()
}
#[doc = "\n Retrieve the delta in milliseconds between two time values. Returns true (1)\n on success and false (0) on failure."]
#[inline]
pub unsafe extern "C" fn cef_time_delta(
    cef_time1: *const cef_time_t,
    cef_time2: *const cef_time_t,
    delta: *mut ::std::os::raw::c_longlong,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_delta)(cef_time1, cef_time2, delta)
}
#[doc = "\n Converts cef_time_t to cef_basetime_t. Returns true (1) on success and\n false (0) on failure.\n"]
#[inline]
pub unsafe extern "C" fn cef_time_to_basetime(
    from: *const cef_time_t,
    to: *mut cef_basetime_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_to_basetime)(from, to)
}
#[doc = "\n Converts cef_basetime_t to cef_time_t. Returns true (1) on success and\n false (0) on failure.\n"]
#[inline]
pub unsafe extern "C" fn cef_time_from_basetime(
    from: cef_basetime_t,
    to: *mut cef_time_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_time_from_basetime)(from, to)
}
#[inline]
pub unsafe extern "C" fn cef_get_xdisplay() -> *mut XDisplay {
    (super::functions().cef_get_xdisplay)()
}
#[doc = "\n Creates a new object.\n"]
#[inline]
pub unsafe extern "C" fn cef_value_create() -> *mut cef_value_t {
    (super::functions().cef_value_create)()
}
#[doc = "\n Creates a new object that is not owned by any other object. The specified\n |data| will be copied.\n"]
#[inline]
pub unsafe extern "C" fn cef_binary_value_create(
    data: *const ::std::os::raw::c_void,
    data_size: usize,
) -> *mut cef_binary_value_t {
    (super::functions().cef_binary_value_create)(data, data_size)
}
#[doc = "\n Creates a new object that is not owned by any other object.\n"]
#[inline]
pub unsafe extern "C" fn cef_dictionary_value_create() -> *mut cef_dictionary_value_t {
    (super::functions().cef_dictionary_value_create)()
}
#[doc = "\n Creates a new object that is not owned by any other object.\n"]
#[inline]
pub unsafe extern "C" fn cef_list_value_create() -> *mut cef_list_value_t {
    (super::functions().cef_list_value_create)()
}
#[doc = "\n Create a new cef_image_t. It will initially be NULL. Use the Add*()\n functions to add representations at different scale factors.\n"]
#[inline]
pub unsafe extern "C" fn cef_image_create() -> *mut cef_image_t {
    (super::functions().cef_image_create)()
}
#[doc = "\n Create a new cef_stream_reader_t object from a file.\n"]
#[inline]
pub unsafe extern "C" fn cef_stream_reader_create_for_file(
    fileName: *const cef_string_t,
) -> *mut cef_stream_reader_t {
    (super::functions().cef_stream_reader_create_for_file)(fileName)
}
#[doc = "\n Create a new cef_stream_reader_t object from data.\n"]
#[inline]
pub unsafe extern "C" fn cef_stream_reader_create_for_data(
    data: *mut ::std::os::raw::c_void,
    size: usize,
) -> *mut cef_stream_reader_t {
    (super::functions().cef_stream_reader_create_for_data)(data, size)
}
#[doc = "\n Create a new cef_stream_reader_t object from a custom handler.\n"]
#[inline]
pub unsafe extern "C" fn cef_stream_reader_create_for_handler(
    handler: *mut cef_read_handler_t,
) -> *mut cef_stream_reader_t {
    (super::functions().cef_stream_reader_create_for_handler)(handler)
}
#[doc = "\n Create a new cef_stream_writer_t object for a file.\n"]
#[inline]
pub unsafe extern "C" fn cef_stream_writer_create_for_file(
    fileName: *const cef_string_t,
) -> *mut cef_stream_writer_t {
    (super::functions().cef_stream_writer_create_for_file)(fileName)
}
#[doc = "\n Create a new cef_stream_writer_t object for a custom handler.\n"]
#[inline]
pub unsafe extern "C" fn cef_stream_writer_create_for_handler(
    handler: *mut cef_write_handler_t,
) -> *mut cef_stream_writer_t {
    (super::functions().cef_stream_writer_create_for_handler)(handler)
}
#[doc = "\n Create a new cef_drag_data_t object.\n"]
#[inline]
pub unsafe extern "C" fn cef_drag_data_create() -> *mut cef_drag_data_t {
    (super::functions().cef_drag_data_create)()
}
#[doc = "\n Create a new cef_process_message_t object with the specified name.\n"]
#[inline]
pub unsafe extern "C" fn cef_process_message_create(
    name: *const cef_string_t,
) -> *mut cef_process_message_t {
    (super::functions().cef_process_message_create)(name)
}
#[doc = "\n Create a new cef_request_t object.\n"]
#[inline]
pub unsafe extern "C" fn cef_request_create() -> *mut cef_request_t {
    (super::functions().cef_request_create)()
}
#[doc = "\n Create a new cef_post_data_t object.\n"]
#[inline]
pub unsafe extern "C" fn cef_post_data_create() -> *mut cef_post_data_t {
    (super::functions().cef_post_data_create)()
}
#[doc = "\n Create a new cef_post_data_element_t object.\n"]
#[inline]
pub unsafe extern "C" fn cef_post_data_element_create() -> *mut cef_post_data_element_t {
    (super::functions().cef_post_data_element_create)()
}
#[doc = "\n Returns the global cookie manager. By default data will be stored at\n cef_settings_t.cache_path if specified or in memory otherwise. If |callback|\n is non-NULL it will be executed asnychronously on the UI thread after the\n manager's storage has been initialized. Using this function is equivalent to\n calling cef_request_context_t::cef_request_context_get_global_context()-\n >GetDefaultCookieManager().\n"]
#[inline]
pub unsafe extern "C" fn cef_cookie_manager_get_global_manager(
    callback: *mut _cef_completion_callback_t,
) -> *mut cef_cookie_manager_t {
    (super::functions().cef_cookie_manager_get_global_manager)(callback)
}
#[doc = "\n Returns the MediaRouter object associated with the global request context.\n If |callback| is non-NULL it will be executed asnychronously on the UI\n thread after the manager's storage has been initialized. Equivalent to\n calling cef_request_context_t::cef_request_context_get_global_context()-\n >get_media_router().\n"]
#[inline]
pub unsafe extern "C" fn cef_media_router_get_global(
    callback: *mut _cef_completion_callback_t,
) -> *mut cef_media_router_t {
    (super::functions().cef_media_router_get_global)(callback)
}
#[doc = "\n Returns the current Chrome Variations configuration (combination of field\n trials and chrome://flags) as equivalent command-line switches\n (`--[enable|disable]-features=XXXX`, etc). These switches can be used to\n apply the same configuration when launching a CEF-based application. See\n https://developer.chrome.com/docs/web-platform/chrome-variations for\n background and details. Note that field trial tests are disabled by default\n in Official CEF builds (via the `disable_fieldtrial_testing_config=true (1)`\n GN flag). This function must be called on the browser process UI thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_preference_manager_get_chrome_variations_as_switches(
    switches: cef_string_list_t,
) {
    (super::functions().cef_preference_manager_get_chrome_variations_as_switches)(switches)
}
#[doc = "\n Returns the current Chrome Variations configuration (combination of field\n trials and chrome://flags) as human-readable strings. This is the human-\n readable equivalent of the \"Active Variations\" section of chrome://version.\n See https://developer.chrome.com/docs/web-platform/chrome-variations for\n background and details. Note that field trial tests are disabled by default\n in Official CEF builds (via the `disable_fieldtrial_testing_config=true (1)`\n GN flag). This function must be called on the browser process UI thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_preference_manager_get_chrome_variations_as_strings(
    strings: cef_string_list_t,
) {
    (super::functions().cef_preference_manager_get_chrome_variations_as_strings)(strings)
}
#[doc = "\n Returns the global preference manager object.\n"]
#[inline]
pub unsafe extern "C" fn cef_preference_manager_get_global() -> *mut cef_preference_manager_t {
    (super::functions().cef_preference_manager_get_global)()
}
#[doc = "\n Returns the global context object.\n"]
#[inline]
pub unsafe extern "C" fn cef_request_context_get_global_context() -> *mut cef_request_context_t {
    (super::functions().cef_request_context_get_global_context)()
}
#[doc = "\n Creates a new context object with the specified |settings| and optional\n |handler|.\n"]
#[inline]
pub unsafe extern "C" fn cef_request_context_create_context(
    settings: *const _cef_request_context_settings_t,
    handler: *mut _cef_request_context_handler_t,
) -> *mut cef_request_context_t {
    (super::functions().cef_request_context_create_context)(settings, handler)
}
#[doc = "\n Creates a new context object that shares storage with |other| and uses an\n optional |handler|.\n"]
#[inline]
pub unsafe extern "C" fn cef_request_context_cef_create_context_shared(
    other: *mut cef_request_context_t,
    handler: *mut _cef_request_context_handler_t,
) -> *mut cef_request_context_t {
    (super::functions().cef_request_context_cef_create_context_shared)(other, handler)
}
#[doc = "\n Create a new browser using the window parameters specified by |windowInfo|.\n All values will be copied internally and the actual window (if any) will be\n created on the UI thread. If |request_context| is NULL the global request\n context will be used. This function can be called on any browser process\n thread and will not block. The optional |extra_info| parameter provides an\n opportunity to specify extra information specific to the created browser\n that will be passed to cef_render_process_handler_t::on_browser_created() in\n the render process.\n"]
#[inline]
pub unsafe extern "C" fn cef_browser_host_create_browser(
    windowInfo: *const cef_window_info_t,
    client: *mut _cef_client_t,
    url: *const cef_string_t,
    settings: *const _cef_browser_settings_t,
    extra_info: *mut _cef_dictionary_value_t,
    request_context: *mut _cef_request_context_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_browser_host_create_browser)(
        windowInfo,
        client,
        url,
        settings,
        extra_info,
        request_context,
    )
}
#[doc = "\n Create a new browser using the window parameters specified by |windowInfo|.\n If |request_context| is NULL the global request context will be used. This\n function can only be called on the browser process UI thread. The optional\n |extra_info| parameter provides an opportunity to specify extra information\n specific to the created browser that will be passed to\n cef_render_process_handler_t::on_browser_created() in the render process.\n"]
#[inline]
pub unsafe extern "C" fn cef_browser_host_create_browser_sync(
    windowInfo: *const cef_window_info_t,
    client: *mut _cef_client_t,
    url: *const cef_string_t,
    settings: *const _cef_browser_settings_t,
    extra_info: *mut _cef_dictionary_value_t,
    request_context: *mut _cef_request_context_t,
) -> *mut cef_browser_t {
    (super::functions().cef_browser_host_create_browser_sync)(
        windowInfo,
        client,
        url,
        settings,
        extra_info,
        request_context,
    )
}
#[doc = "\n Returns the browser (if any) with the specified identifier.\n"]
#[inline]
pub unsafe extern "C" fn cef_browser_host_get_browser_by_identifier(
    browser_id: ::std::os::raw::c_int,
) -> *mut cef_browser_t {
    (super::functions().cef_browser_host_get_browser_by_identifier)(browser_id)
}
#[doc = "\n Create a new MenuModel with the specified |delegate|.\n"]
#[inline]
pub unsafe extern "C" fn cef_menu_model_create(
    delegate: *mut _cef_menu_model_delegate_t,
) -> *mut cef_menu_model_t {
    (super::functions().cef_menu_model_create)(delegate)
}
#[doc = "\n Create a new cef_print_settings_t object.\n"]
#[inline]
pub unsafe extern "C" fn cef_print_settings_create() -> *mut cef_print_settings_t {
    (super::functions().cef_print_settings_create)()
}
#[doc = "\n Create a new cef_response_t object.\n"]
#[inline]
pub unsafe extern "C" fn cef_response_create() -> *mut cef_response_t {
    (super::functions().cef_response_create)()
}
#[doc = "\n Returns true (1) if the certificate status represents an error.\n"]
#[inline]
pub unsafe extern "C" fn cef_is_cert_status_error(
    status: cef_cert_status_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_is_cert_status_error)(status)
}
#[doc = "\n Create a new cef_command_line_t instance.\n"]
#[inline]
pub unsafe extern "C" fn cef_command_line_create() -> *mut cef_command_line_t {
    (super::functions().cef_command_line_create)()
}
#[doc = "\n Returns the singleton global cef_command_line_t object. The returned object\n will be read-only.\n"]
#[inline]
pub unsafe extern "C" fn cef_command_line_get_global() -> *mut cef_command_line_t {
    (super::functions().cef_command_line_get_global)()
}
#[doc = "\n Returns the task runner for the current thread. Only CEF threads will have\n task runners. An NULL reference will be returned if this function is called\n on an invalid thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_task_runner_get_for_current_thread() -> *mut cef_task_runner_t {
    (super::functions().cef_task_runner_get_for_current_thread)()
}
#[doc = "\n Returns the task runner for the specified CEF thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_task_runner_get_for_thread(
    threadId: cef_thread_id_t,
) -> *mut cef_task_runner_t {
    (super::functions().cef_task_runner_get_for_thread)(threadId)
}
#[doc = "\n Returns true (1) if called on the specified thread. Equivalent to using\n cef_task_runner_t::GetForThread(threadId)->belongs_to_current_thread().\n"]
#[inline]
pub unsafe extern "C" fn cef_currently_on(threadId: cef_thread_id_t) -> ::std::os::raw::c_int {
    (super::functions().cef_currently_on)(threadId)
}
#[doc = "\n Post a task for execution on the specified thread. Equivalent to using\n cef_task_runner_t::GetForThread(threadId)->PostTask(task).\n"]
#[inline]
pub unsafe extern "C" fn cef_post_task(
    threadId: cef_thread_id_t,
    task: *mut cef_task_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_post_task)(threadId, task)
}
#[doc = "\n Post a task for delayed execution on the specified thread. Equivalent to\n using cef_task_runner_t::GetForThread(threadId)->PostDelayedTask(task,\n delay_ms).\n"]
#[inline]
pub unsafe extern "C" fn cef_post_delayed_task(
    threadId: cef_thread_id_t,
    task: *mut cef_task_t,
    delay_ms: i64,
) -> ::std::os::raw::c_int {
    (super::functions().cef_post_delayed_task)(threadId, task, delay_ms)
}
#[doc = "\n Returns the current (top) context object in the V8 context stack.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_context_get_current_context() -> *mut cef_v8_context_t {
    (super::functions().cef_v8_context_get_current_context)()
}
#[doc = "\n Returns the entered (bottom) context object in the V8 context stack.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_context_get_entered_context() -> *mut cef_v8_context_t {
    (super::functions().cef_v8_context_get_entered_context)()
}
#[doc = "\n Returns true (1) if V8 is currently inside a context.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_context_in_context() -> ::std::os::raw::c_int {
    (super::functions().cef_v8_context_in_context)()
}
#[doc = "\n Create a new backing store with allocated memory of |byte_length| bytes. The\n memory is uninitialized. This function must be called on a thread with a\n valid V8 isolate. The returned object can safely be passed to other threads.\n Returns nullptr on failure.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_backing_store_create(
    byte_length: usize,
) -> *mut cef_v8_backing_store_t {
    (super::functions().cef_v8_backing_store_create)(byte_length)
}
#[doc = "\n Create a new cef_v8_value_t object of type undefined.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_undefined() -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_undefined)()
}
#[doc = "\n Create a new cef_v8_value_t object of type null.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_null() -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_null)()
}
#[doc = "\n Create a new cef_v8_value_t object of type bool.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_bool(
    value: ::std::os::raw::c_int,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_bool)(value)
}
#[doc = "\n Create a new cef_v8_value_t object of type int.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_int(value: i32) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_int)(value)
}
#[doc = "\n Create a new cef_v8_value_t object of type unsigned int.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_uint(value: u32) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_uint)(value)
}
#[doc = "\n Create a new cef_v8_value_t object of type double.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_double(value: f64) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_double)(value)
}
#[doc = "\n Create a new cef_v8_value_t object of type Date. This function should only\n be called from within the scope of a cef_render_process_handler_t,\n cef_v8_handler_t or cef_v8_accessor_t callback, or in combination with\n calling enter() and exit() on a stored cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_date(date: cef_basetime_t) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_date)(date)
}
#[doc = "\n Create a new cef_v8_value_t object of type string.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_string(
    value: *const cef_string_t,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_string)(value)
}
#[doc = "\n Create a new cef_v8_value_t object of type object with optional accessor\n and/or interceptor. This function should only be called from within the\n scope of a cef_render_process_handler_t, cef_v8_handler_t or\n cef_v8_accessor_t callback, or in combination with calling enter() and\n exit() on a stored cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_object(
    accessor: *mut cef_v8_accessor_t,
    interceptor: *mut cef_v8_interceptor_t,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_object)(accessor, interceptor)
}
#[doc = "\n Create a new cef_v8_value_t object of type array with the specified\n |length|. If |length| is negative the returned array will have length 0.\n This function should only be called from within the scope of a\n cef_render_process_handler_t, cef_v8_handler_t or cef_v8_accessor_t\n callback, or in combination with calling enter() and exit() on a stored\n cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_array(
    length: ::std::os::raw::c_int,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_array)(length)
}
#[doc = "\n Create a new cef_v8_value_t object of type ArrayBuffer which wraps the\n provided |buffer| of size |length| bytes. The ArrayBuffer is externalized,\n meaning that it does not own |buffer|. The caller is responsible for freeing\n |buffer| when requested via a call to\n cef_v8_array_buffer_release_callback_t::ReleaseBuffer. This function should\n only be called from within the scope of a cef_render_process_handler_t,\n cef_v8_handler_t or cef_v8_accessor_t callback, or in combination with\n calling enter() and exit() on a stored cef_v8_context_t reference.\n\n NOTE: Always returns nullptr when V8 sandbox is enabled.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_array_buffer(
    buffer: *mut ::std::os::raw::c_void,
    length: usize,
    release_callback: *mut cef_v8_array_buffer_release_callback_t,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_array_buffer)(buffer, length, release_callback)
}
#[doc = "\n Create a new cef_v8_value_t object of type ArrayBuffer which copies the\n provided |buffer| of size |length| bytes. This function should only be\n called from within the scope of a cef_render_process_handler_t,\n cef_v8_handler_t or cef_v8_accessor_t callback, or in combination with\n calling enter() and exit() on a stored cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_array_buffer_with_copy(
    buffer: *mut ::std::os::raw::c_void,
    length: usize,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_array_buffer_with_copy)(buffer, length)
}
#[doc = "\n Create a new cef_v8_value_t object of type ArrayBuffer from a backing store\n previously created with cef_v8_backing_store_t::cef_translator_test_scoped_l\n ibrary_child_child_create(). This is a zero-copy operation - the ArrayBuffer\n uses the memory already allocated by the backing store. The backing store is\n consumed and becomes invalid after this call. This function should only be\n called from within the scope of a cef_render_process_handler_t,\n cef_v8_handler_t or cef_v8_accessor_t callback, or in combination with\n calling enter() and exit() on a stored cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_array_buffer_from_backing_store(
    backing_store: *mut cef_v8_backing_store_t,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_array_buffer_from_backing_store)(backing_store)
}
#[doc = "\n Create a new cef_v8_value_t object of type function. This function should\n only be called from within the scope of a cef_render_process_handler_t,\n cef_v8_handler_t or cef_v8_accessor_t callback, or in combination with\n calling enter() and exit() on a stored cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_function(
    name: *const cef_string_t,
    handler: *mut cef_v8_handler_t,
) -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_function)(name, handler)
}
#[doc = "\n Create a new cef_v8_value_t object of type Promise. This function should\n only be called from within the scope of a cef_render_process_handler_t,\n cef_v8_handler_t or cef_v8_accessor_t callback, or in combination with\n calling enter() and exit() on a stored cef_v8_context_t reference.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_value_create_promise() -> *mut cef_v8_value_t {
    (super::functions().cef_v8_value_create_promise)()
}
#[doc = "\n Returns the stack trace for the currently active context. |frame_limit| is\n the maximum number of frames that will be captured.\n"]
#[inline]
pub unsafe extern "C" fn cef_v8_stack_trace_get_current(
    frame_limit: ::std::os::raw::c_int,
) -> *mut cef_v8_stack_trace_t {
    (super::functions().cef_v8_stack_trace_get_current)(frame_limit)
}
#[doc = "\n Register a scheme handler factory with the global request context. An NULL\n |domain_name| value for a standard scheme will cause the factory to match\n all domain names. The |domain_name| value will be ignored for non-standard\n schemes. If |scheme_name| is a built-in scheme and no handler is returned by\n |factory| then the built-in scheme handler factory will be called. If\n |scheme_name| is a custom scheme then you must also implement the\n cef_app_t::on_register_custom_schemes() function in all processes. This\n function may be called multiple times to change or remove the factory that\n matches the specified |scheme_name| and optional |domain_name|. Returns\n false (0) if an error occurs. This function may be called on any thread in\n the browser process. Using this function is equivalent to calling cef_reques\n t_context_t::cef_request_context_get_global_context()-\n >register_scheme_handler_factory().\n"]
#[inline]
pub unsafe extern "C" fn cef_register_scheme_handler_factory(
    scheme_name: *const cef_string_t,
    domain_name: *const cef_string_t,
    factory: *mut cef_scheme_handler_factory_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_register_scheme_handler_factory)(scheme_name, domain_name, factory)
}
#[doc = "\n Clear all scheme handler factories registered with the global request\n context. Returns false (0) on error. This function may be called on any\n thread in the browser process. Using this function is equivalent to calling\n cef_request_context_t::cef_request_context_get_global_context()-\n >clear_scheme_handler_factories().\n"]
#[inline]
pub unsafe extern "C" fn cef_clear_scheme_handler_factories() -> ::std::os::raw::c_int {
    (super::functions().cef_clear_scheme_handler_factories)()
}
#[doc = "\n This function should be called from the application entry point function to\n execute a secondary process. It can be used to run secondary processes from\n the browser client executable (default behavior) or from a separate\n executable specified by the cef_settings_t.browser_subprocess_path value. If\n called for the browser process (identified by no \"type\" command-line value)\n it will return immediately with a value of -1. If called for a recognized\n secondary process it will block until the process should exit and then\n return the process exit code. The |application| parameter may be NULL. The\n |windows_sandbox_info| parameter is only used on Windows and may be NULL\n (see cef_sandbox_win.h for details).\n"]
#[inline]
pub unsafe extern "C" fn cef_execute_process(
    args: *const cef_main_args_t,
    application: *mut cef_app_t,
    windows_sandbox_info: *mut ::std::os::raw::c_void,
) -> ::std::os::raw::c_int {
    (super::functions().cef_execute_process)(args, application, windows_sandbox_info)
}
#[doc = "\n This function should be called on the main application thread to initialize\n the CEF browser process. The |application| parameter may be NULL. Returns\n true (1) if initialization succeeds. Returns false (0) if initialization\n fails or if early exit is desired (for example, due to process singleton\n relaunch behavior). If this function returns false (0) then the application\n should exit immediately without calling any other CEF functions except,\n optionally, CefGetExitCode. The |windows_sandbox_info| parameter is only\n used on Windows and may be NULL (see cef_sandbox_win.h for details).\n"]
#[inline]
pub unsafe extern "C" fn cef_initialize(
    args: *const cef_main_args_t,
    settings: *const _cef_settings_t,
    application: *mut cef_app_t,
    windows_sandbox_info: *mut ::std::os::raw::c_void,
) -> ::std::os::raw::c_int {
    (super::functions().cef_initialize)(args, settings, application, windows_sandbox_info)
}
#[doc = "\n This function can optionally be called on the main application thread after\n CefInitialize to retrieve the initialization exit code. When CefInitialize\n returns true (1) the exit code will be 0 (CEF_RESULT_CODE_NORMAL_EXIT).\n Otherwise, see cef_resultcode_t for possible exit code values including\n browser process initialization errors and normal early exit conditions (such\n as CEF_RESULT_CODE_NORMAL_EXIT_PROCESS_NOTIFIED for process singleton\n relaunch behavior).\n"]
#[inline]
pub unsafe extern "C" fn cef_get_exit_code() -> ::std::os::raw::c_int {
    (super::functions().cef_get_exit_code)()
}
#[doc = "\n This function should be called on the main application thread to shut down\n the CEF browser process before the application exits. Do not call any other\n CEF functions after calling this function.\n"]
#[inline]
pub unsafe extern "C" fn cef_shutdown() {
    (super::functions().cef_shutdown)()
}
#[doc = "\n Perform a single iteration of CEF message loop processing. This function is\n provided for cases where the CEF message loop must be integrated into an\n existing application message loop. Use of this function is not recommended\n for most users; use either the cef_run_message_loop() function or\n cef_settings_t.multi_threaded_message_loop if possible. When using this\n function care must be taken to balance performance against excessive CPU\n usage. It is recommended to enable the cef_settings_t.external_message_pump\n option when using this function so that\n cef_browser_process_handler_t::on_schedule_message_pump_work() callbacks can\n facilitate the scheduling process.\n\n This function must be called regularly, including when external_message_pump\n is enabled and no on_schedule_message_pump_work() callback has been\n received. Scheduling callbacks do not provide a complete sequence of\n requests for processing all CEF work. A maximum interval of approximately 33\n milliseconds between calls (30 calls per second) is recommended. Calling too\n infrequently may starve CEF work; calling too frequently may increase CPU\n usage.\n\n This function should only be called on the main application thread and only\n if cef_initialize() is called with a\n cef_settings_t.multi_threaded_message_loop value of false (0). Avoid\n recursively calling this function; defer additional work until the active\n call returns. This function will not block.\n"]
#[inline]
pub unsafe extern "C" fn cef_do_message_loop_work() {
    (super::functions().cef_do_message_loop_work)()
}
#[doc = "\n Run the CEF message loop. Use this function instead of an application-\n provided message loop to get the best balance between performance and CPU\n usage. This function should only be called on the main application thread\n and only if cef_initialize() is called with a\n cef_settings_t.multi_threaded_message_loop value of false (0). This function\n will block until a quit message is received by the system.\n"]
#[inline]
pub unsafe extern "C" fn cef_run_message_loop() {
    (super::functions().cef_run_message_loop)()
}
#[doc = "\n Quit the CEF message loop that was started by calling\n cef_run_message_loop(). This function should only be called on the main\n application thread and only if cef_run_message_loop() was used.\n"]
#[inline]
pub unsafe extern "C" fn cef_quit_message_loop() {
    (super::functions().cef_quit_message_loop)()
}
#[doc = "\n Set to true (1) before calling OS APIs on the CEF UI thread that will enter\n a native message loop (see usage restrictions below). Set to false (0) after\n exiting the native message loop. On Windows, use the CefSetOSModalLoop\n function instead in cases like native top menus where resize of the browser\n content is not required, or in cases like printer APIs where reentrancy\n safety cannot be guaranteed.\n\n Nested processing of Chromium tasks is disabled by default because common\n controls and/or printer functions may use nested native message loops that\n lead to unplanned reentrancy. This function re-enables nested processing in\n the scope of an upcoming native message loop. It must only be used in cases\n where the stack is reentrancy safe and processing nestable tasks is\n explicitly safe. Do not use in cases (like the printer example) where an OS\n API may experience unplanned reentrancy as a result of a new task executing\n immediately.\n\n For instance,\n - The UI thread is running a message loop.\n - It receives a task #1 and executes it.\n - The task #1 implicitly starts a nested message loop. For example, via\n   Windows APIs such as MessageBox or GetSaveFileName, or default handling of\n   a user-initiated drag/resize operation (e.g. DefWindowProc handling of\n   WM_SYSCOMMAND for SC_MOVE/SC_SIZE).\n - The UI thread receives a task #2 before or while in this second message\n   loop.\n - With NestableTasksAllowed set to true (1), the task #2 will run right\n   away. Otherwise, it will be executed right after task #1 completes at\n   \"thread message loop level\".\n"]
#[inline]
pub unsafe extern "C" fn cef_set_nestable_tasks_allowed(allowed: ::std::os::raw::c_int) {
    (super::functions().cef_set_nestable_tasks_allowed)(allowed)
}
#[doc = "\n Returns the global cef_component_updater_t singleton. Returns nullptr if\n called from the incorrect thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_component_updater_get() -> *mut cef_component_updater_t {
    (super::functions().cef_component_updater_get)()
}
#[doc = "\n Crash reporting is configured using an INI-style config file named\n \"crash_reporter.cfg\". On Windows and Linux this file must be placed next to\n the main application executable. On macOS this file must be placed in the\n top-level app bundle Resources directory (e.g.\n \"<appname>.app/Contents/Resources\"). File contents are as follows:\n\n <pre>\n  # Comments start with a hash character and must be on their own line.\n\n  [Config]\n  ProductName=<Value of the \"prod\" crash key; defaults to \"cef\">\n  ProductVersion=<Value of the \"ver\" crash key; defaults to the CEF version>\n  AppName=<Windows only; App-specific folder name component for storing crash\n           information; default to \"CEF\">\n  ExternalHandler=<Windows only; Name of the external handler exe to use\n                   instead of re-launching the main exe; default to empty>\n  BrowserCrashForwardingEnabled=<macOS only; True if browser process crashes\n                                 should be forwarded to the system crash\n                                 reporter; default to false>\n  ServerURL=<crash server URL; default to empty>\n  RateLimitEnabled=<True if uploads should be rate limited; default to true>\n  MaxUploadsPerDay=<Max uploads per 24 hours, used if rate limit is enabled;\n                    default to 5>\n  MaxDatabaseSizeInMb=<Total crash report disk usage greater than this value\n                       will cause older reports to be deleted; default to 20>\n  MaxDatabaseAgeInDays=<Crash reports older than this value will be deleted;\n                        default to 5>\n\n  [CrashKeys]\n  my_key1=<small|medium|large>\n  my_key2=<small|medium|large>\n </pre>\n\n <b>Config section:</b>\n\n If \"ProductName\" and/or \"ProductVersion\" are set then the specified values\n will be included in the crash dump metadata. On macOS if these values are\n set to NULL then they will be retrieved from the Info.plist file using the\n \"CFBundleName\" and \"CFBundleShortVersionString\" keys respectively.\n\n If \"AppName\" is set on Windows then crash report information (metrics,\n database and dumps) will be stored locally on disk under the\n \"C:\\Users\\[CurrentUser]\\AppData\\Local\\[AppName]\\User Data\" folder. On other\n platforms the cef_settings_t.root_cache_path value will be used.\n\n If \"ExternalHandler\" is set on Windows then the specified exe will be\n launched as the crashpad-handler instead of re-launching the main process\n exe. The value can be an absolute path or a path relative to the main exe\n directory. On Linux the cef_settings_t.browser_subprocess_path value will be\n used. On macOS the existing subprocess app bundle will be used.\n\n If \"BrowserCrashForwardingEnabled\" is set to true (1) on macOS then browser\n process crashes will be forwarded to the system crash reporter. This results\n in the crash UI dialog being displayed to the user and crash reports being\n logged under \"~/Library/Logs/DiagnosticReports\". Forwarding of crash reports\n from non-browser processes and Debug builds is always disabled.\n\n If \"ServerURL\" is set then crashes will be uploaded as a multi-part POST\n request to the specified URL. Otherwise, reports will only be stored locally\n on disk.\n\n If \"RateLimitEnabled\" is set to true (1) then crash report uploads will be\n rate limited as follows:\n  1. If \"MaxUploadsPerDay\" is set to a positive value then at most the\n     specified number of crashes will be uploaded in each 24 hour period.\n  2. If crash upload fails due to a network or server error then an\n     incremental backoff delay up to a maximum of 24 hours will be applied\n     for retries.\n  3. If a backoff delay is applied and \"MaxUploadsPerDay\" is > 1 then the\n     \"MaxUploadsPerDay\" value will be reduced to 1 until the client is\n     restarted. This helps to avoid an upload flood when the network or\n     server error is resolved.\n Rate limiting is not supported on Linux.\n\n If \"MaxDatabaseSizeInMb\" is set to a positive value then crash report\n storage on disk will be limited to that size in megabytes. For example, on\n Windows each dump is about 600KB so a \"MaxDatabaseSizeInMb\" value of 20\n equates to about 34 crash reports stored on disk. Not supported on Linux.\n\n If \"MaxDatabaseAgeInDays\" is set to a positive value then crash reports\n older than the specified age in days will be deleted. Not supported on\n Linux.\n\n <b>CrashKeys section:</b>\n\n A maximum of 26 crash keys of each size can be specified for use by the\n application. Crash key values will be truncated based on the specified size\n (small = 64 bytes, medium = 256 bytes, large = 1024 bytes). The value of\n crash keys can be set from any thread or process using the\n CefSetCrashKeyValue function. These key/value pairs will be sent to the\n crash server along with the crash dump file.\n"]
#[inline]
pub unsafe extern "C" fn cef_crash_reporting_enabled() -> ::std::os::raw::c_int {
    (super::functions().cef_crash_reporting_enabled)()
}
#[doc = "\n Sets or clears a specific key-value pair from the crash metadata.\n"]
#[inline]
pub unsafe extern "C" fn cef_set_crash_key_value(
    key: *const cef_string_t,
    value: *const cef_string_t,
) {
    (super::functions().cef_set_crash_key_value)(key, value)
}
#[doc = "\n Creates a directory and all parent directories if they don't already exist.\n Returns true (1) on successful creation or if the directory already exists.\n The directory is only readable by the current user. Calling this function on\n the browser process UI or IO threads is not allowed.\n"]
#[inline]
pub unsafe extern "C" fn cef_create_directory(
    full_path: *const cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_create_directory)(full_path)
}
#[doc = "\n Get the temporary directory provided by the system.\n\n WARNING: In general, you should use the temp directory variants below\n instead of this function. Those variants will ensure that the proper\n permissions are set so that other users on the system can't edit them while\n they're open (which could lead to security issues).\n"]
#[inline]
pub unsafe extern "C" fn cef_get_temp_directory(
    temp_dir: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_get_temp_directory)(temp_dir)
}
#[doc = "\n Creates a new directory. On Windows if |prefix| is provided the new\n directory name is in the format of \"prefixyyyy\". Returns true (1) on success\n and sets |new_temp_path| to the full path of the directory that was created.\n The directory is only readable by the current user. Calling this function on\n the browser process UI or IO threads is not allowed.\n"]
#[inline]
pub unsafe extern "C" fn cef_create_new_temp_directory(
    prefix: *const cef_string_t,
    new_temp_path: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_create_new_temp_directory)(prefix, new_temp_path)
}
#[doc = "\n Creates a directory within another directory. Extra characters will be\n appended to |prefix| to ensure that the new directory does not have the same\n name as an existing directory. Returns true (1) on success and sets\n |new_dir| to the full path of the directory that was created. The directory\n is only readable by the current user. Calling this function on the browser\n process UI or IO threads is not allowed.\n"]
#[inline]
pub unsafe extern "C" fn cef_create_temp_directory_in_directory(
    base_dir: *const cef_string_t,
    prefix: *const cef_string_t,
    new_dir: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_create_temp_directory_in_directory)(base_dir, prefix, new_dir)
}
#[doc = "\n Returns true (1) if the given path exists and is a directory. Calling this\n function on the browser process UI or IO threads is not allowed.\n"]
#[inline]
pub unsafe extern "C" fn cef_directory_exists(path: *const cef_string_t) -> ::std::os::raw::c_int {
    (super::functions().cef_directory_exists)(path)
}
#[doc = "\n Deletes the given path whether it's a file or a directory. If |path| is a\n directory all contents will be deleted.  If |recursive| is true (1) any sub-\n directories and their contents will also be deleted (equivalent to executing\n \"rm -rf\", so use with caution). On POSIX environments if |path| is a\n symbolic link then only the symlink will be deleted. Returns true (1) on\n successful deletion or if |path| does not exist. Calling this function on\n the browser process UI or IO threads is not allowed.\n"]
#[inline]
pub unsafe extern "C" fn cef_delete_file(
    path: *const cef_string_t,
    recursive: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_delete_file)(path, recursive)
}
#[doc = "\n Writes the contents of |src_dir| into a zip archive at |dest_file|. If\n |include_hidden_files| is true (1) files starting with \".\" will be included.\n Returns true (1) on success.  Calling this function on the browser process\n UI or IO threads is not allowed.\n"]
#[inline]
pub unsafe extern "C" fn cef_zip_directory(
    src_dir: *const cef_string_t,
    dest_file: *const cef_string_t,
    include_hidden_files: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_zip_directory)(src_dir, dest_file, include_hidden_files)
}
#[doc = "\n Loads the existing \"Certificate Revocation Lists\" file that is managed by\n Google Chrome. This file can generally be found in Chrome's User Data\n directory (e.g. \"C:\\Users\\[User]\\AppData\\Local\\Google\\Chrome\\User Data\\\" on\n Windows) and is updated periodically by Chrome's component updater service.\n Must be called in the browser process after the context has been\n initialized. See https://dev.chromium.org/Home/chromium-security/crlsets for\n background.\n"]
#[inline]
pub unsafe extern "C" fn cef_load_crlsets_file(path: *const cef_string_t) {
    (super::functions().cef_load_crlsets_file)(path)
}
#[doc = "\n Returns true (1) if the application text direction is right-to-left.\n"]
#[inline]
pub unsafe extern "C" fn cef_is_rtl() -> ::std::os::raw::c_int {
    (super::functions().cef_is_rtl)()
}
#[doc = "\n Add an entry to the cross-origin access whitelist.\n\n The same-origin policy restricts how scripts hosted from different origins\n (scheme + domain + port) can communicate. By default, scripts can only\n access resources with the same origin. Scripts hosted on the HTTP and HTTPS\n schemes (but no other schemes) can use the \"Access-Control-Allow-Origin\"\n header to allow cross-origin requests. For example,\n https://source.example.com can make XMLHttpRequest requests on\n http://target.example.com if the http://target.example.com request returns\n an \"Access-Control-Allow-Origin: https://source.example.com\" response\n header.\n\n Scripts in separate frames or iframes and hosted from the same protocol and\n domain suffix can execute cross-origin JavaScript if both pages set the\n document.domain value to the same domain suffix. For example,\n scheme://foo.example.com and scheme://bar.example.com can communicate using\n JavaScript if both domains set document.domain=\"example.com\".\n\n This function is used to allow access to origins that would otherwise\n violate the same-origin policy. Scripts hosted underneath the fully\n qualified |source_origin| URL (like http://www.example.com) will be allowed\n access to all resources hosted on the specified |target_protocol| and\n |target_domain|. If |target_domain| is non-NULL and\n |allow_target_subdomains| is false (0) only exact domain matches will be\n allowed. If |target_domain| contains a top- level domain component (like\n \"example.com\") and |allow_target_subdomains| is true (1) sub-domain matches\n will be allowed. If |target_domain| is NULL and |allow_target_subdomains| if\n true (1) all domains and IP addresses will be allowed.\n\n This function cannot be used to bypass the restrictions on local or display\n isolated schemes. See the comments on CefRegisterCustomScheme for more\n information.\n\n This function may be called on any thread. Returns false (0) if\n |source_origin| is invalid or the whitelist cannot be accessed.\n"]
#[inline]
pub unsafe extern "C" fn cef_add_cross_origin_whitelist_entry(
    source_origin: *const cef_string_t,
    target_protocol: *const cef_string_t,
    target_domain: *const cef_string_t,
    allow_target_subdomains: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_add_cross_origin_whitelist_entry)(
        source_origin,
        target_protocol,
        target_domain,
        allow_target_subdomains,
    )
}
#[doc = "\n Remove an entry from the cross-origin access whitelist. Returns false (0) if\n |source_origin| is invalid or the whitelist cannot be accessed.\n"]
#[inline]
pub unsafe extern "C" fn cef_remove_cross_origin_whitelist_entry(
    source_origin: *const cef_string_t,
    target_protocol: *const cef_string_t,
    target_domain: *const cef_string_t,
    allow_target_subdomains: ::std::os::raw::c_int,
) -> ::std::os::raw::c_int {
    (super::functions().cef_remove_cross_origin_whitelist_entry)(
        source_origin,
        target_protocol,
        target_domain,
        allow_target_subdomains,
    )
}
#[doc = "\n Remove all entries from the cross-origin access whitelist. Returns false (0)\n if the whitelist cannot be accessed.\n"]
#[inline]
pub unsafe extern "C" fn cef_clear_cross_origin_whitelist() -> ::std::os::raw::c_int {
    (super::functions().cef_clear_cross_origin_whitelist)()
}
#[doc = "\n Combines specified |base_url| and |relative_url| into |resolved_url|.\n Returns false (0) if one of the URLs is NULL or invalid.\n"]
#[inline]
pub unsafe extern "C" fn cef_resolve_url(
    base_url: *const cef_string_t,
    relative_url: *const cef_string_t,
    resolved_url: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_resolve_url)(base_url, relative_url, resolved_url)
}
#[doc = "\n Parse the specified |url| into its component parts. Returns false (0) if the\n URL is NULL or invalid.\n"]
#[inline]
pub unsafe extern "C" fn cef_parse_url(
    url: *const cef_string_t,
    parts: *mut _cef_urlparts_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_parse_url)(url, parts)
}
#[doc = "\n Creates a URL from the specified |parts|, which must contain a non-NULL spec\n or a non-NULL host and path (at a minimum), but not both. Returns false (0)\n if |parts| isn't initialized as described.\n"]
#[inline]
pub unsafe extern "C" fn cef_create_url(
    parts: *const _cef_urlparts_t,
    url: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_create_url)(parts, url)
}
#[doc = "\n This is a convenience function for formatting a URL in a concise and human-\n friendly way to help users make security-related decisions (or in other\n circumstances when people need to distinguish sites, origins, or otherwise-\n simplified URLs from each other). Internationalized domain names (IDN) may\n be presented in Unicode if the conversion is considered safe. The returned\n value will (a) omit the path for standard schemes, excepting file and\n filesystem, and (b) omit the port if it is the default for the scheme. Do\n not use this for URLs which will be parsed or sent to other applications.\n"]
#[inline]
pub unsafe extern "C" fn cef_format_url_for_security_display(
    origin_url: *const cef_string_t,
) -> cef_string_userfree_t {
    (super::functions().cef_format_url_for_security_display)(origin_url)
}
#[doc = "\n Returns the mime type for the specified file extension or an NULL string if\n unknown.\n"]
#[inline]
pub unsafe extern "C" fn cef_get_mime_type(
    extension: *const cef_string_t,
) -> cef_string_userfree_t {
    (super::functions().cef_get_mime_type)(extension)
}
#[doc = "\n Get the extensions associated with the given mime type. This should be\n passed in lower case. There could be multiple extensions for a given mime\n type, like \"html,htm\" for \"text/html\", or \"txt,text,html,...\" for \"text/*\".\n Any existing elements in the provided vector will not be erased.\n"]
#[inline]
pub unsafe extern "C" fn cef_get_extensions_for_mime_type(
    mime_type: *const cef_string_t,
    extensions: cef_string_list_t,
) {
    (super::functions().cef_get_extensions_for_mime_type)(mime_type, extensions)
}
#[doc = "\n Encodes |data| as a base64 string.\n"]
#[inline]
pub unsafe extern "C" fn cef_base64_encode(
    data: *const ::std::os::raw::c_void,
    data_size: usize,
) -> cef_string_userfree_t {
    (super::functions().cef_base64_encode)(data, data_size)
}
#[doc = "\n Decodes the base64 encoded string |data|. The returned value will be NULL if\n the decoding fails.\n"]
#[inline]
pub unsafe extern "C" fn cef_base64_decode(data: *const cef_string_t) -> *mut _cef_binary_value_t {
    (super::functions().cef_base64_decode)(data)
}
#[doc = "\n Escapes characters in |text| which are unsuitable for use as a query\n parameter value. Everything except alphanumerics and -_.!~*'() will be\n converted to \"%XX\". If |use_plus| is true (1) spaces will change to \"+\". The\n result is basically the same as encodeURIComponent in Javacript.\n"]
#[inline]
pub unsafe extern "C" fn cef_uriencode(
    text: *const cef_string_t,
    use_plus: ::std::os::raw::c_int,
) -> cef_string_userfree_t {
    (super::functions().cef_uriencode)(text, use_plus)
}
#[doc = "\n Unescapes |text| and returns the result. Unescaping consists of looking for\n the exact pattern \"%XX\" where each X is a hex digit and converting to the\n character with the numerical value of those digits (e.g. \"i%20=%203%3b\"\n unescapes to \"i = 3;\"). If |convert_to_utf8| is true (1) this function will\n attempt to interpret the initial decoded result as UTF-8. If the result is\n convertable into UTF-8 it will be returned as converted. Otherwise the\n initial decoded result will be returned.  The |unescape_rule| parameter\n supports further customization the decoding process.\n"]
#[inline]
pub unsafe extern "C" fn cef_uridecode(
    text: *const cef_string_t,
    convert_to_utf8: ::std::os::raw::c_int,
    unescape_rule: cef_uri_unescape_rule_t,
) -> cef_string_userfree_t {
    (super::functions().cef_uridecode)(text, convert_to_utf8, unescape_rule)
}
#[doc = "\n Parses the specified |json_string| and returns a dictionary or list\n representation. If JSON parsing fails this function returns NULL.\n"]
#[inline]
pub unsafe extern "C" fn cef_parse_json(
    json_string: *const cef_string_t,
    options: cef_json_parser_options_t,
) -> *mut _cef_value_t {
    (super::functions().cef_parse_json)(json_string, options)
}
#[doc = "\n Parses the specified UTF8-encoded |json| buffer of size |json_size| and\n returns a dictionary or list representation. If JSON parsing fails this\n function returns NULL.\n"]
#[inline]
pub unsafe extern "C" fn cef_parse_json_buffer(
    json: *const ::std::os::raw::c_void,
    json_size: usize,
    options: cef_json_parser_options_t,
) -> *mut _cef_value_t {
    (super::functions().cef_parse_json_buffer)(json, json_size, options)
}
#[doc = "\n Parses the specified |json_string| and returns a dictionary or list\n representation. If JSON parsing fails this function returns NULL and\n populates |error_msg_out| with a formatted error message.\n"]
#[inline]
pub unsafe extern "C" fn cef_parse_jsonand_return_error(
    json_string: *const cef_string_t,
    options: cef_json_parser_options_t,
    error_msg_out: *mut cef_string_t,
) -> *mut _cef_value_t {
    (super::functions().cef_parse_jsonand_return_error)(json_string, options, error_msg_out)
}
#[doc = "\n Generates a JSON string from the specified root |node| which should be a\n dictionary or list value. Returns an NULL string on failure. This function\n requires exclusive access to |node| including any underlying data.\n"]
#[inline]
pub unsafe extern "C" fn cef_write_json(
    node: *mut _cef_value_t,
    options: cef_json_writer_options_t,
) -> cef_string_userfree_t {
    (super::functions().cef_write_json)(node, options)
}
#[doc = "\n Retrieve the path associated with the specified |key|. Returns true (1) on\n success. Can be called on any thread in the browser process.\n"]
#[inline]
pub unsafe extern "C" fn cef_get_path(
    key: cef_path_key_t,
    path: *mut cef_string_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_get_path)(key, path)
}
#[doc = "\n Launches the process specified via |command_line|. Returns true (1) upon\n success. Must be called on the browser process TID_PROCESS_LAUNCHER thread.\n\n Unix-specific notes:\n - All file descriptors open in the parent process will be closed in the\n   child process except for stdin, stdout, and stderr.\n - If the first argument on the command line does not contain a slash, PATH\n   will be searched. (See man execvp.)\n"]
#[inline]
pub unsafe extern "C" fn cef_launch_process(
    command_line: *mut _cef_command_line_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_launch_process)(command_line)
}
#[doc = "\n Returns the global resource bundle instance.\n"]
#[inline]
pub unsafe extern "C" fn cef_resource_bundle_get_global() -> *mut cef_resource_bundle_t {
    (super::functions().cef_resource_bundle_get_global)()
}
#[doc = "\n Create a new server that binds to |address| and |port|. |address| must be a\n valid IPv4 or IPv6 address (e.g. 127.0.0.1 or ::1) and |port| must be a port\n number outside of the reserved range (e.g. between 1025 and 65535 on most\n platforms). |backlog| is the maximum number of pending connections. A new\n thread will be created for each CreateServer call (the \"dedicated server\n thread\"). It is therefore recommended to use a different\n cef_server_handler_t instance for each CreateServer call to avoid thread\n safety issues in the cef_server_handler_t implementation. The\n cef_server_handler_t::OnServerCreated function will be called on the\n dedicated server thread to report success or failure. See\n cef_server_handler_t::OnServerCreated documentation for a description of\n server lifespan.\n"]
#[inline]
pub unsafe extern "C" fn cef_server_create(
    address: *const cef_string_t,
    port: u16,
    backlog: ::std::os::raw::c_int,
    handler: *mut _cef_server_handler_t,
) {
    (super::functions().cef_server_create)(address, port, backlog, handler)
}
#[doc = "\n Creates a new cef_shared_process_message_builder_t with the specified |name|\n and shared memory region of specified |byte_size|.\n"]
#[inline]
pub unsafe extern "C" fn cef_shared_process_message_builder_create(
    name: *const cef_string_t,
    byte_size: usize,
) -> *mut cef_shared_process_message_builder_t {
    (super::functions().cef_shared_process_message_builder_create)(name, byte_size)
}
#[doc = "\n Returns the global task manager object. Returns nullptr if the function was\n called from the incorrect thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_task_manager_get() -> *mut cef_task_manager_t {
    (super::functions().cef_task_manager_get)()
}
#[doc = "\n Returns the current platform thread ID.\n"]
#[inline]
pub unsafe extern "C" fn cef_get_current_platform_thread_id() -> cef_platform_thread_id_t {
    (super::functions().cef_get_current_platform_thread_id)()
}
#[doc = "\n Returns the current platform thread handle.\n"]
#[inline]
pub unsafe extern "C" fn cef_get_current_platform_thread_handle() -> cef_platform_thread_handle_t {
    (super::functions().cef_get_current_platform_thread_handle)()
}
#[doc = "\n Create and start a new thread. This function does not block waiting for the\n thread to run initialization. |display_name| is the name that will be used\n to identify the thread. |priority| is the thread execution priority.\n |message_loop_type| indicates the set of asynchronous events that the thread\n can process. If |stoppable| is true (1) the thread will stopped and joined\n on destruction or when stop() is called; otherwise, the thread cannot be\n stopped and will be leaked on shutdown. On Windows the |com_init_mode| value\n specifies how COM will be initialized for the thread. If |com_init_mode| is\n set to COM_INIT_MODE_STA then |message_loop_type| must be set to ML_TYPE_UI.\n"]
#[inline]
pub unsafe extern "C" fn cef_thread_create(
    display_name: *const cef_string_t,
    priority: cef_thread_priority_t,
    message_loop_type: cef_message_loop_type_t,
    stoppable: ::std::os::raw::c_int,
    com_init_mode: cef_com_init_mode_t,
) -> *mut cef_thread_t {
    (super::functions().cef_thread_create)(
        display_name,
        priority,
        message_loop_type,
        stoppable,
        com_init_mode,
    )
}
#[doc = "\n Start tracing events on all processes. Tracing is initialized asynchronously\n and |callback| will be executed on the UI thread after initialization is\n complete.\n\n If CefBeginTracing was called previously, or if a CefEndTracingAsync call is\n pending, CefBeginTracing will fail and return false (0).\n\n |categories| is a comma-delimited list of category wildcards. A category can\n have an optional '-' prefix to make it an excluded category. Having both\n included and excluded categories in the same list is not supported.\n\n Examples:\n - \"test_MyTest*\"\n - \"test_MyTest*,test_OtherStuff\"\n - \"-excluded_category1,-excluded_category2\"\n\n This function must be called on the browser process UI thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_begin_tracing(
    categories: *const cef_string_t,
    callback: *mut _cef_completion_callback_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_begin_tracing)(categories, callback)
}
#[doc = "\n Stop tracing events on all processes.\n\n This function will fail and return false (0) if a previous call to\n CefEndTracingAsync is already pending or if CefBeginTracing was not called.\n\n |tracing_file| is the path at which tracing data will be written and\n |callback| is the callback that will be executed once all processes have\n sent their trace data. If |tracing_file| is NULL a new temporary file path\n will be used. If |callback| is NULL no trace data will be written.\n\n This function must be called on the browser process UI thread.\n"]
#[inline]
pub unsafe extern "C" fn cef_end_tracing(
    tracing_file: *const cef_string_t,
    callback: *mut cef_end_tracing_callback_t,
) -> ::std::os::raw::c_int {
    (super::functions().cef_end_tracing)(tracing_file, callback)
}
#[doc = "\n Returns the current system trace time or, if none is defined, the current\n high-res time. Can be used by clients to synchronize with the time\n information in trace events.\n"]
#[inline]
pub unsafe extern "C" fn cef_now_from_system_trace_time() -> i64 {
    (super::functions().cef_now_from_system_trace_time)()
}
#[doc = "\n Create a new URL request that is not associated with a specific browser or\n frame. Use cef_frame_t::CreateURLRequest instead if you want the request to\n have this association, in which case it may be handled differently (see\n documentation on that function). A request created with this function may\n only originate from the browser process, and will behave as follows:\n   - It may be intercepted by the client via CefResourceRequestHandler or\n     CefSchemeHandlerFactory.\n   - POST data may only contain only a single element of type PDE_TYPE_FILE\n     or PDE_TYPE_BYTES.\n   - If |request_context| is empty the global request context will be used.\n\n The |request| object will be marked as read-only after calling this\n function.\n"]
#[inline]
pub unsafe extern "C" fn cef_urlrequest_create(
    request: *mut _cef_request_t,
    client: *mut _cef_urlrequest_client_t,
    request_context: *mut _cef_request_context_t,
) -> *mut cef_urlrequest_t {
    (super::functions().cef_urlrequest_create)(request, client, request_context)
}
#[doc = "\n Create a new waitable event. If |automatic_reset| is true (1) then the event\n state is automatically reset to un-signaled after a single waiting thread\n has been released; otherwise, the state remains signaled until reset() is\n called manually. If |initially_signaled| is true (1) then the event will\n start in the signaled state.\n"]
#[inline]
pub unsafe extern "C" fn cef_waitable_event_create(
    automatic_reset: ::std::os::raw::c_int,
    initially_signaled: ::std::os::raw::c_int,
) -> *mut cef_waitable_event_t {
    (super::functions().cef_waitable_event_create)(automatic_reset, initially_signaled)
}
#[doc = "\n Create a new cef_xml_reader_t object. The returned object's functions can\n only be called from the thread that created the object.\n"]
#[inline]
pub unsafe extern "C" fn cef_xml_reader_create(
    stream: *mut _cef_stream_reader_t,
    encodingType: cef_xml_encoding_type_t,
    URI: *const cef_string_t,
) -> *mut cef_xml_reader_t {
    (super::functions().cef_xml_reader_create)(stream, encodingType, URI)
}
#[doc = "\n Create a new cef_zip_reader_t object. The returned object's functions can\n only be called from the thread that created the object.\n"]
#[inline]
pub unsafe extern "C" fn cef_zip_reader_create(
    stream: *mut _cef_stream_reader_t,
) -> *mut cef_zip_reader_t {
    (super::functions().cef_zip_reader_create)(stream)
}
#[doc = "\n Create a new BrowserView. The underlying cef_browser_t will not be created\n until this view is added to the views hierarchy. The optional |extra_info|\n parameter provides an opportunity to specify extra information specific to\n the created browser that will be passed to\n cef_render_process_handler_t::on_browser_created() in the render process.\n"]
#[inline]
pub unsafe extern "C" fn cef_browser_view_create(
    client: *mut _cef_client_t,
    url: *const cef_string_t,
    settings: *const _cef_browser_settings_t,
    extra_info: *mut _cef_dictionary_value_t,
    request_context: *mut _cef_request_context_t,
    delegate: *mut _cef_browser_view_delegate_t,
) -> *mut cef_browser_view_t {
    (super::functions().cef_browser_view_create)(
        client,
        url,
        settings,
        extra_info,
        request_context,
        delegate,
    )
}
#[doc = "\n Returns the BrowserView associated with |browser|.\n"]
#[inline]
pub unsafe extern "C" fn cef_browser_view_get_for_browser(
    browser: *mut _cef_browser_t,
) -> *mut cef_browser_view_t {
    (super::functions().cef_browser_view_get_for_browser)(browser)
}
#[doc = "\n Returns the primary Display.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_get_primary() -> *mut cef_display_t {
    (super::functions().cef_display_get_primary)()
}
#[doc = "\n Returns the Display nearest |point|. Set |input_pixel_coords| to true (1) if\n |point| is in pixel screen coordinates instead of DIP screen coordinates.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_get_nearest_point(
    point: *const cef_point_t,
    input_pixel_coords: ::std::os::raw::c_int,
) -> *mut cef_display_t {
    (super::functions().cef_display_get_nearest_point)(point, input_pixel_coords)
}
#[doc = "\n Returns the Display that most closely intersects |bounds|.  Set\n |input_pixel_coords| to true (1) if |bounds| is in pixel screen coordinates\n instead of DIP screen coordinates.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_get_matching_bounds(
    bounds: *const cef_rect_t,
    input_pixel_coords: ::std::os::raw::c_int,
) -> *mut cef_display_t {
    (super::functions().cef_display_get_matching_bounds)(bounds, input_pixel_coords)
}
#[doc = "\n Returns the total number of Displays. Mirrored displays are excluded; this\n function is intended to return the number of distinct, usable displays.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_get_count() -> usize {
    (super::functions().cef_display_get_count)()
}
#[doc = "\n Returns all Displays. Mirrored displays are excluded; this function is\n intended to return distinct, usable displays.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_get_alls(
    displaysCount: *mut usize,
    displays: *mut *mut cef_display_t,
) {
    (super::functions().cef_display_get_alls)(displaysCount, displays)
}
#[doc = "\n Convert |point| from DIP screen coordinates to pixel screen coordinates.\n This function is only used on Windows.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_convert_screen_point_to_pixels(
    point: *const cef_point_t,
) -> cef_point_t {
    (super::functions().cef_display_convert_screen_point_to_pixels)(point)
}
#[doc = "\n Convert |point| from pixel screen coordinates to DIP screen coordinates.\n This function is only used on Windows.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_convert_screen_point_from_pixels(
    point: *const cef_point_t,
) -> cef_point_t {
    (super::functions().cef_display_convert_screen_point_from_pixels)(point)
}
#[doc = "\n Convert |rect| from DIP screen coordinates to pixel screen coordinates. This\n function is only used on Windows.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_convert_screen_rect_to_pixels(
    rect: *const cef_rect_t,
) -> cef_rect_t {
    (super::functions().cef_display_convert_screen_rect_to_pixels)(rect)
}
#[doc = "\n Convert |rect| from pixel screen coordinates to DIP screen coordinates. This\n function is only used on Windows.\n"]
#[inline]
pub unsafe extern "C" fn cef_display_convert_screen_rect_from_pixels(
    rect: *const cef_rect_t,
) -> cef_rect_t {
    (super::functions().cef_display_convert_screen_rect_from_pixels)(rect)
}
#[doc = "\n Create a new LabelButton. A |delegate| must be provided to handle the button\n click. |text| will be shown on the LabelButton and used as the default\n accessible name.\n"]
#[inline]
pub unsafe extern "C" fn cef_label_button_create(
    delegate: *mut _cef_button_delegate_t,
    text: *const cef_string_t,
) -> *mut cef_label_button_t {
    (super::functions().cef_label_button_create)(delegate, text)
}
#[doc = "\n Create a new MenuButton. A |delegate| must be provided to call show_menu()\n when the button is clicked. |text| will be shown on the MenuButton and used\n as the default accessible name. If |with_frame| is true (1) the button will\n have a visible frame at all times, center alignment, additional padding and\n a default minimum size of 70x33 DIP. If |with_frame| is false (0) the button\n will only have a visible frame on hover/press, left alignment, less padding\n and no default minimum size.\n"]
#[inline]
pub unsafe extern "C" fn cef_menu_button_create(
    delegate: *mut _cef_menu_button_delegate_t,
    text: *const cef_string_t,
) -> *mut cef_menu_button_t {
    (super::functions().cef_menu_button_create)(delegate, text)
}
#[doc = "\n Create a new Panel.\n"]
#[inline]
pub unsafe extern "C" fn cef_panel_create(
    delegate: *mut _cef_panel_delegate_t,
) -> *mut cef_panel_t {
    (super::functions().cef_panel_create)(delegate)
}
#[doc = "\n Create a new ScrollView.\n"]
#[inline]
pub unsafe extern "C" fn cef_scroll_view_create(
    delegate: *mut _cef_view_delegate_t,
) -> *mut cef_scroll_view_t {
    (super::functions().cef_scroll_view_create)(delegate)
}
#[doc = "\n Create a new Textfield.\n"]
#[inline]
pub unsafe extern "C" fn cef_textfield_create(
    delegate: *mut _cef_textfield_delegate_t,
) -> *mut cef_textfield_t {
    (super::functions().cef_textfield_create)(delegate)
}
#[doc = "\n Create a new Window.\n"]
#[inline]
pub unsafe extern "C" fn cef_window_create_top_level(
    delegate: *mut _cef_window_delegate_t,
) -> *mut cef_window_t {
    (super::functions().cef_window_create_top_level)(delegate)
}
#[doc = "\n Returns the numeric ID value for an IDR |name| from cef_pack_resources.h or\n -1 if |name| is unrecognized by the current CEF/Chromium build. This\n function provides version-safe mapping of resource IDR names to\n version-specific numeric ID values. Numeric ID values are likely to change\n across CEF/Chromium versions but names generally remain the same.\n"]
#[inline]
pub unsafe extern "C" fn cef_id_for_pack_resource_name(
    name: *const ::std::os::raw::c_char,
) -> ::std::os::raw::c_int {
    (super::functions().cef_id_for_pack_resource_name)(name)
}
#[doc = "\n Returns the numeric ID value for an IDS |name| from cef_pack_strings.h or -1\n if |name| is unrecognized by the current CEF/Chromium build. This function\n provides version-safe mapping of string IDS names to version-specific\n numeric ID values. Numeric ID values are likely to change across\n CEF/Chromium versions but names generally remain the same.\n"]
#[inline]
pub unsafe extern "C" fn cef_id_for_pack_string_name(
    name: *const ::std::os::raw::c_char,
) -> ::std::os::raw::c_int {
    (super::functions().cef_id_for_pack_string_name)(name)
}
#[doc = "\n Returns the numeric ID value for an IDC |name| from cef_command_ids.h or -1\n if |name| is unrecognized by the current CEF/Chromium build. This function\n provides version-safe mapping of command IDC names to version-specific\n numeric ID values. Numeric ID values are likely to change across\n CEF/Chromium versions but names generally remain the same.\n"]
#[inline]
pub unsafe extern "C" fn cef_id_for_command_id_name(
    name: *const ::std::os::raw::c_char,
) -> ::std::os::raw::c_int {
    (super::functions().cef_id_for_command_id_name)(name)
}
