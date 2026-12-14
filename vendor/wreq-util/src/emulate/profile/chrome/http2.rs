macro_rules! headers_stream_dependency {
    () => {
        // Weight is stored minus one: 255 on the wire is 256, Chrome's
        // HEADERS priority weight for a u=0 document stream. Real Chrome
        // varies the weight per request by urgency (u=0 -> 256 document/
        // style/font, u=1 -> 220 script/fetch, u=2 -> 183 image) and
        // chains each stream onto the newest open stream, but the
        // wreq/http2 stack only accepts one connection-level constant
        // (Http2Options::headers_stream_dependency; SendRequest has no
        // per-request dependency), so every stream shares this value.
        // The document stream is first and carries the guard/navigation
        // decision, so the constant matches the document instead of the
        // script weight (219) it used to carry, which contradicted the
        // `priority: u=0, i` header on the same HEADERS frame.
        StreamDependency::new(StreamId::zero(), 255, true)
    };
}

macro_rules! pseudo_order {
    () => {
        PseudoOrder::builder()
            .extend([
                PseudoId::Method,
                PseudoId::Authority,
                PseudoId::Scheme,
                PseudoId::Path,
            ])
            .build()
    };
}

macro_rules! settings_order {
    () => {
        SettingsOrder::builder()
            .extend([
                SettingId::HeaderTableSize,
                SettingId::EnablePush,
                SettingId::MaxConcurrentStreams,
                SettingId::InitialWindowSize,
                SettingId::MaxFrameSize,
                SettingId::MaxHeaderListSize,
                SettingId::EnableConnectProtocol,
                SettingId::NoRfc7540Priorities,
            ])
            .build()
    };
}

macro_rules! http2_options {
    (@base $builder:expr) => {
        $builder
            .initial_window_size(6291456)
            .initial_connection_window_size(15728640)
            .max_header_list_size(262144)
            .header_table_size(65536)
            .headers_stream_dependency(headers_stream_dependency!())
            .headers_pseudo_order(pseudo_order!())
            .settings_order(settings_order!())
    };

    (1) => {
        http2_options!(@base Http2Options::builder())
            .max_concurrent_streams(1000)
            .build()
    };
    (2) => {
        http2_options!(@base Http2Options::builder())
            .max_concurrent_streams(1000)
            .enable_push(false)
            .build()
    };
    (3) => {
        http2_options!(@base Http2Options::builder())
            .enable_push(false)
            .build()
    };
}
