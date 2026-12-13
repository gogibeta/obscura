use anyhow::{Context, Result, bail, ensure};
use std::io::{Cursor, Read};

pub const MAX_REQUEST_BYTES: usize = 256 * 1024;
pub const MAX_SHADER_SOURCE_BYTES: usize = 64 * 1024;
pub const MAX_BUFFER_BYTES: usize = 128 * 1024;
pub const MAX_TEXTURE_UPLOAD_BYTES: usize = 128 * 1024;
pub const MAX_MATRIX_COMPONENTS: usize = 4096;
const MAX_READBACK_BYTES: usize = 64 * 1024 * 1024;
// Status byte zero is success; 1..=5 index these recoverable GL errors.
pub const GL_ERRORS: [u32; 5] = [0x0500, 0x0501, 0x0502, 0x0505, 0x0506];

pub fn depth_storage_bytes(width: u32, height: u32) -> Result<usize> {
    ensure!(
        width <= 4096 && height <= 4096,
        "depth dimensions exceed budget"
    );
    // Allow for native depth storage using four bytes even for DEPTH_COMPONENT16.
    let bytes = width as usize * height as usize * 4;
    ensure!(bytes <= 8 * 1024 * 1024, "depth storage exceeds budget");
    Ok(bytes)
}

pub fn matrix_count(dimension: u32, transpose: bool, components: usize) -> Result<usize> {
    ensure!(
        (2..=4).contains(&dimension) && !transpose,
        "invalid matrix dimension or transpose"
    );
    let size = (dimension * dimension) as usize;
    ensure!(
        components >= size
            && components <= MAX_MATRIX_COMPONENTS
            && components.is_multiple_of(size),
        "invalid matrix component count"
    );
    Ok(components / size)
}

pub fn compressed_format(format: u32) -> bool {
    matches!(
        format,
        0x83f0..=0x83f3 | 0x8c4c..=0x8c4f | 0x8d64 | 0x93b0..=0x93bd
    )
}

pub fn texture_storage_bytes(width: u32, height: u32) -> Result<usize> {
    ensure!(
        width <= 4096 && height <= 4096,
        "texture dimensions exceed budget"
    );
    Ok(width as usize * height as usize * 4)
}

pub fn texture_upload_bytes(width: u32, height: u32) -> Result<usize> {
    ensure!(
        width <= 4096 && height <= 4096,
        "texture dimensions exceed budget"
    );
    let bytes = width as usize * height as usize * 4;
    ensure!(
        bytes <= MAX_TEXTURE_UPLOAD_BYTES,
        "texture upload exceeds budget"
    );
    Ok(bytes)
}

#[derive(Debug, PartialEq)]
pub enum Command {
    Clear([f32; 4]),
    ReadPixels,
    CreateShader {
        id: u32,
        kind: u32,
    },
    ShaderSource {
        id: u32,
        source: String,
    },
    CompileShader(u32),
    ShaderStatus(u32),
    DeleteShader(u32),
    ShaderInfoLog(u32),
    CreateProgram(u32),
    AttachShader {
        program: u32,
        shader: u32,
    },
    DetachShader {
        program: u32,
        shader: u32,
    },
    LinkProgram(u32),
    ProgramStatus(u32),
    ProgramInfoLog(u32),
    DeleteProgram(u32),
    UseProgram(u32),
    BindAttribLocation {
        program: u32,
        index: u32,
        name: String,
    },
    CreateBuffer(u32),
    BufferData {
        id: u32,
        data: Vec<u8>,
    },
    BufferSubData { id: u32, target: u32, offset: u32, data: Vec<u8> },
    DeleteBuffer(u32),
    VertexAttribPointer {
        index: u32,
        buffer: u32,
        size: u32,
        stride: u32,
        offset: u32,
    },
    VertexAttribPointerTyped {
        index: u32,
        buffer: u32,
        size: u32,
        kind: u32,
        normalized: bool,
        stride: u32,
        offset: u32,
    },
    EnableVertexAttrib {
        index: u32,
        enabled: bool,
    },
    DrawArrays {
        mode: u32,
        first: u32,
        count: u32,
    },
    CreateTexture(u32),
    BindTexture2D {
        unit: u32,
        id: u32,
    },
    TextureImage2D {
        unit: u32,
        width: u32,
        height: u32,
        data: Vec<u8>,
    },
    TextureSubImage2D {
        unit: u32,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        data: Vec<u8>,
    },
    GenerateMipmap(u32),
    TextureAllocate2D {
        unit: u32,
        width: u32,
        height: u32,
    },
    TextureParameter {
        unit: u32,
        pname: u32,
        value: u32,
    },
    DeleteTexture(u32),
    Uniform1i {
        program: u32,
        name: String,
        value: i32,
    },
    Uniform4f {
        program: u32,
        name: String,
        value: [f32; 4],
    },
    IndexBufferData {
        id: u32,
        data: Vec<u8>,
    },
    DrawElements {
        buffer: u32,
        mode: u32,
        count: u32,
        kind: u32,
        offset: u32,
    },
    DrawArraysInstanced {
        mode: u32,
        first: u32,
        count: u32,
        instances: u32,
    },
    DrawElementsInstanced {
        buffer: u32,
        mode: u32,
        count: u32,
        kind: u32,
        offset: u32,
        instances: u32,
    },
    VertexAttribDivisor {
        index: u32,
        divisor: u32,
    },
    CreateVertexArray(u32),
    BindVertexArray(u32),
    DeleteVertexArray(u32),
    IsVertexArray(u32),
    DrawBuffers(Vec<u32>),
    CompressedTextureImage2D {
        unit: u32,
        level: u32,
        format: u32,
        width: u32,
        height: u32,
        data: Vec<u8>,
    },
    CompressedTextureSubImage2D {
        unit: u32,
        level: u32,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        format: u32,
        data: Vec<u8>,
    },
    RequestExtension(u32),
    BlitFramebuffer {
        src_x0: i32,
        src_y0: i32,
        src_x1: i32,
        src_y1: i32,
        dst_x0: i32,
        dst_y0: i32,
        dst_x1: i32,
        dst_y1: i32,
        mask: u32,
        filter: u32,
    },
    RenderbufferStorageMultisample {
        id: u32,
        samples: u32,
        format: u32,
        width: u32,
        height: u32,
    },
    VertexAttribIPointer {
        index: u32,
        buffer: u32,
        size: u32,
        kind: u32,
        stride: u32,
        offset: u32,
    },
    ReadBuffer(u32),
    BindFramebufferTarget {
        target: u32,
        id: u32,
    },
    CreateQuery(u32),
    DeleteQuery(u32),
    IsQuery(u32),
    BeginQuery {
        target: u32,
        id: u32,
    },
    EndQuery(u32),
    QueryParameter {
        id: u32,
        pname: u32,
    },
    CreateSampler(u32),
    DeleteSampler(u32),
    IsSampler(u32),
    BindSampler {
        unit: u32,
        id: u32,
    },
    SamplerParameter {
        id: u32,
        pname: u32,
        value: u32,
        is_float: bool,
    },
    SamplerParameterQuery {
        id: u32,
        pname: u32,
    },
    CreateSync(u32),
    DeleteSync(u32),
    IsSync(u32),
    ClientWaitSync {
        id: u32,
        flags: u32,
        timeout_lo: u32,
        timeout_hi: u32,
    },
    SyncParameter {
        id: u32,
        pname: u32,
    },
    WaitSync(u32),
    TargetBufferData {
        id: u32,
        target: u32,
        data: Vec<u8>,
    },
    BindBufferBase {
        target: u32,
        index: u32,
        id: u32,
    },
    BindBufferRange {
        target: u32,
        index: u32,
        id: u32,
        offset: u32,
        size: u32,
    },
    UniformBlockIndex {
        program: u32,
        name: String,
    },
    UniformBlockBinding {
        program: u32,
        index: u32,
        binding: u32,
    },
    ActiveUniformBlockParameter {
        program: u32,
        index: u32,
        pname: u32,
    },
    UniformIndices {
        program: u32,
        names: Vec<String>,
    },
    ActiveUniforms {
        program: u32,
        pname: u32,
        indices: Vec<u32>,
    },
    CreateTransformFeedback(u32),
    DeleteTransformFeedback(u32),
    IsTransformFeedback(u32),
    BindTransformFeedback(u32),
    BeginTransformFeedback(u32),
    EndTransformFeedback,
    PauseTransformFeedback,
    ResumeTransformFeedback,
    TransformFeedbackVaryings {
        program: u32,
        buffer_mode: u32,
        names: Vec<String>,
    },
    TransformFeedbackVarying {
        program: u32,
        index: u32,
    },
    UniformBlockName {
        program: u32,
        index: u32,
    },
    FramebufferTexture2DAttachment {
        attachment: u32,
        textarget: u32,
        texture: u32,
        level: u32,
    },
    FramebufferTextureLayer {
        attachment: u32,
        texture: u32,
        level: u32,
        layer: u32,
    },
    BindTextureTarget {
        unit: u32,
        target: u32,
        id: u32,
    },
    TexStorage2D {
        unit: u32,
        levels: u32,
        internalformat: u32,
        width: u32,
        height: u32,
    },
    TexStorage3D {
        unit: u32,
        target: u32,
        levels: u32,
        internalformat: u32,
        width: u32,
        height: u32,
        depth: u32,
    },
    TexImage3D {
        unit: u32,
        target: u32,
        level: u32,
        internalformat: u32,
        width: u32,
        height: u32,
        depth: u32,
        format: u32,
        kind: u32,
        data: Vec<u8>,
    },
    TexSubImage3D {
        unit: u32,
        target: u32,
        level: u32,
        x: u32,
        y: u32,
        z: u32,
        width: u32,
        height: u32,
        depth: u32,
        format: u32,
        kind: u32,
        data: Vec<u8>,
    },
    TextureParameterTarget {
        unit: u32,
        target: u32,
        pname: u32,
        value: u32,
    },
    GenerateMipmapTarget {
        unit: u32,
        target: u32,
    },
    Viewport {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    },
    UniformMatrix {
        program: u32,
        name: String,
        dimension: u32,
        transpose: bool,
        value: Vec<f32>,
    },
    CreateFramebuffer(u32),
    BindFramebuffer(u32),
    FramebufferTexture2D(u32),
    FramebufferStatus,
    FramebufferAttachmentParameter { attachment: u32, pname: u32 },
    RenderbufferParameter { id: u32, pname: u32 },
    DeleteFramebuffer(u32),
    CreateDepthBuffer(u32),
    DepthBufferStorage {
        id: u32,
        width: u32,
        height: u32,
    },
    FramebufferDepthBuffer(u32),
    RenderbufferStorage { id: u32, format: u32, width: u32, height: u32 },
    Capability { capability: u32, enabled: bool },
    ClearStencil(i32),
    StencilFunc { face: u32, function: u32, reference: i32, mask: u32 },
    StencilMask { face: u32, mask: u32 },
    StencilOp { face: u32, fail: u32, depth_fail: u32, depth_pass: u32 },
    FramebufferRenderbuffer { attachment: u32, id: u32 },
    DeleteDepthBuffer(u32),
    DepthTest(bool),
    DepthFunc(u32),
    DepthMask(bool),
    ClearDepth(f32),
    Blend(bool),
    BlendFuncSeparate {
        src_rgb: u32,
        dst_rgb: u32,
        src_alpha: u32,
        dst_alpha: u32,
    },
    BlendEquationSeparate {
        rgb: u32,
        alpha: u32,
    },
    BlendColor([f32; 4]),
    ScissorTest(bool),
    Scissor {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    },
    ColorMask([bool; 4]),
    Cull(bool),
    CullFace(u32),
    FrontFace(u32),
    GetError,
    ReadDrawingBuffer,
    GetParameter(u32),
    GetAttribLocation {
        program: u32,
        name: String,
    },
    GetUniformLocation {
        program: u32,
        name: String,
    },
    ProgramParameter {
        id: u32,
        pname: u32,
    },
    ShaderParameter {
        id: u32,
        pname: u32,
    },
    ActiveInfo {
        program: u32,
        index: u32,
        uniform: bool,
    },
    ShaderPrecision {
        shader: u32,
        precision: u32,
    },
    VertexAttribValue {
        index: u32,
        value: [f32; 4],
    },
    CurrentVertexAttrib(u32),
    UniformInt {
        program: u32,
        name: String,
        components: u32,
        value: Vec<i32>,
    },
    UniformFloat {
        program: u32,
        name: String,
        components: u32,
        value: Vec<f32>,
    },
    ClearColor([f32; 4]),
    ClearMask(u32),
    DepthClearValue(f32),
    Resize {
        width: u32,
        height: u32,
    },
    ResetDrawingBuffer,
    ReadPixelsRect {
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    },
}
impl Command {
    pub fn reply_bytes(&self, pixel_bytes: usize) -> Option<usize> {
        match self {
            Self::ReadPixels | Self::ReadDrawingBuffer => Some(pixel_bytes),
            Self::ShaderStatus(_)
            | Self::ProgramStatus(_)
            | Self::FramebufferStatus
            | Self::IsVertexArray(_)
            | Self::IsQuery(_)
            | Self::IsSampler(_)
            | Self::IsSync(_)
            | Self::IsTransformFeedback(_)
            | Self::UniformBlockIndex { .. }
            | Self::QueryParameter { .. }
            | Self::SamplerParameterQuery { .. }
            | Self::ClientWaitSync { .. }
            | Self::SyncParameter { .. }
            | Self::RequestExtension(_)
            | Self::GetError => Some(4),
            Self::ShaderInfoLog(_) | Self::ProgramInfoLog(_) => Some(4104),
            Self::GetParameter(_) => Some(264),
            Self::CurrentVertexAttrib(_) => Some(16),
            Self::FramebufferAttachmentParameter { .. }
            | Self::RenderbufferParameter { .. } => Some(4),
            Self::GetAttribLocation { .. }
            | Self::GetUniformLocation { .. }
            | Self::ProgramParameter { .. }
            | Self::ShaderParameter { .. } => Some(4),
            Self::ActiveInfo { .. } | Self::TransformFeedbackVarying { .. } => Some(268),
            Self::ActiveUniformBlockParameter { .. }
            | Self::UniformIndices { .. }
            | Self::ActiveUniforms { .. }
            | Self::UniformBlockName { .. } => Some(264),
            Self::ShaderPrecision { .. } => Some(12),
            Self::ReadPixelsRect { width, height, .. } => {
                Some(*width as usize * *height as usize * 4)
            }
            _ => None,
        }
    }
}
#[derive(Debug, PartialEq)]
pub struct Batch {
    pub width: u32,
    pub height: u32,
    pub commands: Vec<Command>,
}
impl Batch {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() <= MAX_REQUEST_BYTES,
            "graphics request too large"
        );
        let mut input = Cursor::new(bytes);
        let mut magic = [0; 4];
        input.read_exact(&mut magic)?;
        ensure!(&magic == b"OGL1", "unsupported graphics protocol");
        fn word(input: &mut impl Read) -> Result<u32> {
            let mut bytes = [0; 4];
            input.read_exact(&mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        }
        let width = word(&mut input)?;
        let height = word(&mut input)?;
        let mut count = [0; 2];
        input.read_exact(&mut count)?;
        let count = u16::from_le_bytes(count) as usize;
        ensure!((1..=64).contains(&count), "invalid graphics command count");
        let mut commands = Vec::with_capacity(count);
        for _ in 0..count {
            let mut opcode = [0];
            input.read_exact(&mut opcode)?;
            commands.push(match opcode[0] {
                1 => {
                    let mut color = [0.; 4];
                    for channel in &mut color {
                        *channel = f32::from_bits(word(&mut input)?);
                    }
                    Command::Clear(color)
                }
                2 => Command::ReadPixels,
                3 => Command::CreateShader {
                    id: word(&mut input)?,
                    kind: word(&mut input)?,
                },
                4 => {
                    let id = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(
                        length <= MAX_SHADER_SOURCE_BYTES,
                        "shader source exceeds budget"
                    );
                    let mut source = vec![0; length];
                    input.read_exact(&mut source)?;
                    Command::ShaderSource {
                        id,
                        source: String::from_utf8(source)?,
                    }
                }
                5 => Command::CompileShader(word(&mut input)?),
                6 => Command::ShaderStatus(word(&mut input)?),
                7 => Command::DeleteShader(word(&mut input)?),
                8 => Command::ShaderInfoLog(word(&mut input)?),
                9 => Command::CreateProgram(word(&mut input)?),
                10 => Command::AttachShader {
                    program: word(&mut input)?,
                    shader: word(&mut input)?,
                },
                11 => Command::DetachShader {
                    program: word(&mut input)?,
                    shader: word(&mut input)?,
                },
                12 => Command::LinkProgram(word(&mut input)?),
                13 => Command::ProgramStatus(word(&mut input)?),
                14 => Command::ProgramInfoLog(word(&mut input)?),
                15 => Command::DeleteProgram(word(&mut input)?),
                16 => Command::UseProgram(word(&mut input)?),
                17 => {
                    let program = word(&mut input)?;
                    let index = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= 256, "attribute name too long");
                    let mut name = vec![0; length];
                    input.read_exact(&mut name)?;
                    Command::BindAttribLocation {
                        program,
                        index,
                        name: String::from_utf8(name)?,
                    }
                }
                18 => Command::CreateBuffer(word(&mut input)?),
                19 | 31 => {
                    let id = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_BUFFER_BYTES, "buffer upload too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    if opcode[0] == 19 {
                        Command::BufferData { id, data }
                    } else {
                        Command::IndexBufferData { id, data }
                    }
                }
                20 => Command::DeleteBuffer(word(&mut input)?),
                21 => Command::VertexAttribPointer {
                    index: word(&mut input)?,
                    buffer: word(&mut input)?,
                    size: word(&mut input)?,
                    stride: word(&mut input)?,
                    offset: word(&mut input)?,
                },
                22 => {
                    let index = word(&mut input)?;
                    let enabled = word(&mut input)?;
                    ensure!(enabled <= 1, "invalid attribute enable flag");
                    Command::EnableVertexAttrib {
                        index,
                        enabled: enabled != 0,
                    }
                }
                23 => Command::DrawArrays {
                    mode: word(&mut input)?,
                    first: word(&mut input)?,
                    count: word(&mut input)?,
                },
                24 => Command::CreateTexture(word(&mut input)?),
                25 => Command::BindTexture2D {
                    unit: word(&mut input)?,
                    id: word(&mut input)?,
                },
                26 | 60 => {
                    let unit = word(&mut input)?;
                    let (x, y) = if opcode[0] == 60 {
                        (word(&mut input)? as i32, word(&mut input)? as i32)
                    } else {
                        (0, 0)
                    };
                    let width = word(&mut input)?;
                    let height = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(
                        length == texture_upload_bytes(width, height)?,
                        "texture byte count mismatch"
                    );
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    if opcode[0] == 60 {
                        Command::TextureSubImage2D {
                            unit,
                            x,
                            y,
                            width,
                            height,
                            data,
                        }
                    } else {
                        Command::TextureImage2D {
                            unit,
                            width,
                            height,
                            data,
                        }
                    }
                }
                27 => Command::TextureParameter {
                    unit: word(&mut input)?,
                    pname: word(&mut input)?,
                    value: word(&mut input)?,
                },
                28 => Command::DeleteTexture(word(&mut input)?),
                29 | 30 => {
                    let program = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= 256, "uniform name too long");
                    let mut name = vec![0; length];
                    input.read_exact(&mut name)?;
                    let name = String::from_utf8(name)?;
                    if opcode[0] == 29 {
                        Command::Uniform1i {
                            program,
                            name,
                            value: word(&mut input)? as i32,
                        }
                    } else {
                        let mut value = [0.; 4];
                        for component in &mut value {
                            *component = f32::from_bits(word(&mut input)?);
                        }
                        Command::Uniform4f {
                            program,
                            name,
                            value,
                        }
                    }
                }
                32 => Command::DrawElements {
                    buffer: word(&mut input)?,
                    mode: word(&mut input)?,
                    count: word(&mut input)?,
                    kind: word(&mut input)?,
                    offset: word(&mut input)?,
                },
                33 => Command::Viewport {
                    x: word(&mut input)? as i32,
                    y: word(&mut input)? as i32,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                34 => {
                    let program = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= 256, "uniform name too long");
                    let mut name = vec![0; length];
                    input.read_exact(&mut name)?;
                    let name = String::from_utf8(name)?;
                    let dimension = word(&mut input)?;
                    let transpose = word(&mut input)?;
                    ensure!(transpose == 0, "matrix transpose must be false");
                    let components = word(&mut input)? as usize;
                    matrix_count(dimension, false, components)?;
                    let mut value = Vec::with_capacity(components);
                    for _ in 0..components {
                        value.push(f32::from_bits(word(&mut input)?));
                    }
                    Command::UniformMatrix {
                        program,
                        name,
                        dimension,
                        transpose: false,
                        value,
                    }
                }
                35 => Command::CreateFramebuffer(word(&mut input)?),
                36 => Command::BindFramebuffer(word(&mut input)?),
                37 => Command::FramebufferTexture2D(word(&mut input)?),
                38 => Command::FramebufferStatus,
                39 => Command::DeleteFramebuffer(word(&mut input)?),
                40 => Command::CreateDepthBuffer(word(&mut input)?),
                41 => Command::DepthBufferStorage {
                    id: word(&mut input)?,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                42 => Command::FramebufferDepthBuffer(word(&mut input)?),
                43 => Command::DeleteDepthBuffer(word(&mut input)?),
                44 | 46 => {
                    let value = word(&mut input)?;
                    ensure!(value <= 1, "invalid depth boolean");
                    if opcode[0] == 44 {
                        Command::DepthTest(value != 0)
                    } else {
                        Command::DepthMask(value != 0)
                    }
                }
                45 => Command::DepthFunc(word(&mut input)?),
                47 => Command::ClearDepth(f32::from_bits(word(&mut input)?)),
                48 => {
                    let value = word(&mut input)?;
                    ensure!(value <= 1, "invalid blend boolean");
                    Command::Blend(value != 0)
                }
                49 => Command::BlendFuncSeparate {
                    src_rgb: word(&mut input)?,
                    dst_rgb: word(&mut input)?,
                    src_alpha: word(&mut input)?,
                    dst_alpha: word(&mut input)?,
                },
                50 => Command::BlendEquationSeparate {
                    rgb: word(&mut input)?,
                    alpha: word(&mut input)?,
                },
                51 => Command::BlendColor([
                    f32::from_bits(word(&mut input)?),
                    f32::from_bits(word(&mut input)?),
                    f32::from_bits(word(&mut input)?),
                    f32::from_bits(word(&mut input)?),
                ]),
                52 | 55 => {
                    let value = word(&mut input)?;
                    ensure!(value <= 1, "invalid raster boolean");
                    if opcode[0] == 52 {
                        Command::ScissorTest(value != 0)
                    } else {
                        Command::Cull(value != 0)
                    }
                }
                53 => Command::Scissor {
                    x: word(&mut input)? as i32,
                    y: word(&mut input)? as i32,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                54 => {
                    let mut mask = [false; 4];
                    for channel in &mut mask {
                        let value = word(&mut input)?;
                        ensure!(value <= 1, "invalid color mask boolean");
                        *channel = value != 0;
                    }
                    Command::ColorMask(mask)
                }
                56 => Command::CullFace(word(&mut input)?),
                57 => Command::FrontFace(word(&mut input)?),
                58 => Command::GetError,
                59 => Command::ReadDrawingBuffer,
                61 => Command::GetParameter(word(&mut input)?),
                62 | 63 | 68 | 77 => {
                    let program = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= 256, "graphics name too long");
                    let mut name = vec![0; length];
                    input.read_exact(&mut name)?;
                    let name = String::from_utf8(name)?;
                    match opcode[0] {
                        62 => Command::GetAttribLocation { program, name },
                        63 => Command::GetUniformLocation { program, name },
                        _ => {
                            let components = word(&mut input)?;
                            let length = word(&mut input)? as usize;
                            ensure!(length <= MAX_MATRIX_COMPONENTS, "uniform upload too large");
                            if opcode[0] == 77 {
                                let mut value = Vec::with_capacity(length);
                                for _ in 0..length {
                                    value.push(word(&mut input)? as i32);
                                }
                                Command::UniformInt {
                                    program,
                                    name,
                                    components,
                                    value,
                                }
                            } else {
                                let mut value = Vec::with_capacity(length);
                                for _ in 0..length {
                                    value.push(f32::from_bits(word(&mut input)?));
                                }
                                Command::UniformFloat {
                                    program,
                                    name,
                                    components,
                                    value,
                                }
                            }
                        }
                    }
                }
                64 | 65 => {
                    let id = word(&mut input)?;
                    let pname = word(&mut input)?;
                    if opcode[0] == 64 {
                        Command::ProgramParameter { id, pname }
                    } else {
                        Command::ShaderParameter { id, pname }
                    }
                }
                66 => {
                    let program = word(&mut input)?;
                    let index = word(&mut input)?;
                    let uniform = word(&mut input)?;
                    ensure!(uniform <= 1, "invalid reflection boolean");
                    Command::ActiveInfo {
                        program,
                        index,
                        uniform: uniform != 0,
                    }
                }
                67 => Command::ShaderPrecision {
                    shader: word(&mut input)?,
                    precision: word(&mut input)?,
                },
                69 => {
                    let mut color = [0.; 4];
                    for value in &mut color {
                        *value = f32::from_bits(word(&mut input)?);
                    }
                    Command::ClearColor(color)
                }
                70 => Command::ClearMask(word(&mut input)?),
                71 => Command::DepthClearValue(f32::from_bits(word(&mut input)?)),
                72 => Command::Resize {
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                73 => Command::ResetDrawingBuffer,
                74 => Command::ReadPixelsRect {
                    x: word(&mut input)? as i32,
                    y: word(&mut input)? as i32,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                75 => Command::GenerateMipmap(word(&mut input)?),
                76 => Command::TextureAllocate2D {
                    unit: word(&mut input)?,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                78 => Command::VertexAttribValue {
                    index: word(&mut input)?,
                    value: [
                        f32::from_bits(word(&mut input)?),
                        f32::from_bits(word(&mut input)?),
                        f32::from_bits(word(&mut input)?),
                        f32::from_bits(word(&mut input)?),
                    ],
                },
                79 => Command::CurrentVertexAttrib(word(&mut input)?),
                80 => Command::FramebufferAttachmentParameter {
                    attachment: word(&mut input)?,
                    pname: word(&mut input)?,
                },
                81 => {
                    let id = word(&mut input)?;
                    let target = word(&mut input)?;
                    let offset = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_BUFFER_BYTES, "buffer upload too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    Command::BufferSubData { id, target, offset, data }
                }
                82 => Command::RenderbufferParameter {
                    id: word(&mut input)?,
                    pname: word(&mut input)?,
                },
                83 => {
                    let index = word(&mut input)?;
                    let buffer = word(&mut input)?;
                    let size = word(&mut input)?;
                    let kind = word(&mut input)?;
                    let normalized = word(&mut input)?;
                    ensure!(normalized <= 1, "invalid attribute normalization flag");
                    Command::VertexAttribPointerTyped {
                        index, buffer, size, kind, normalized: normalized != 0,
                        stride: word(&mut input)?, offset: word(&mut input)?,
                    }
                }
                84 => Command::RenderbufferStorage {
                    id: word(&mut input)?, format: word(&mut input)?,
                    width: word(&mut input)?, height: word(&mut input)?,
                },
                85 => Command::FramebufferRenderbuffer {
                    attachment: word(&mut input)?, id: word(&mut input)?,
                },
                86 => {
                    let capability = word(&mut input)?;
                    let enabled = word(&mut input)?;
                    ensure!(enabled <= 1, "invalid capability flag");
                    Command::Capability { capability, enabled: enabled != 0 }
                }
                87 => Command::ClearStencil(word(&mut input)? as i32),
                88 => Command::StencilFunc { face: word(&mut input)?, function: word(&mut input)?,
                    reference: word(&mut input)? as i32, mask: word(&mut input)? },
                89 => Command::StencilMask { face: word(&mut input)?, mask: word(&mut input)? },
                90 => Command::StencilOp { face: word(&mut input)?, fail: word(&mut input)?,
                    depth_fail: word(&mut input)?, depth_pass: word(&mut input)? },
                91 => Command::DrawArraysInstanced {
                    mode: word(&mut input)?,
                    first: word(&mut input)?,
                    count: word(&mut input)?,
                    instances: word(&mut input)?,
                },
                92 => Command::DrawElementsInstanced {
                    buffer: word(&mut input)?,
                    mode: word(&mut input)?,
                    count: word(&mut input)?,
                    kind: word(&mut input)?,
                    offset: word(&mut input)?,
                    instances: word(&mut input)?,
                },
                93 => Command::VertexAttribDivisor {
                    index: word(&mut input)?,
                    divisor: word(&mut input)?,
                },
                94 => Command::CreateVertexArray(word(&mut input)?),
                95 => Command::BindVertexArray(word(&mut input)?),
                96 => Command::DeleteVertexArray(word(&mut input)?),
                97 => Command::IsVertexArray(word(&mut input)?),
                101 => Command::RequestExtension(word(&mut input)?),
                102 => Command::BlitFramebuffer {
                    src_x0: word(&mut input)? as i32,
                    src_y0: word(&mut input)? as i32,
                    src_x1: word(&mut input)? as i32,
                    src_y1: word(&mut input)? as i32,
                    dst_x0: word(&mut input)? as i32,
                    dst_y0: word(&mut input)? as i32,
                    dst_x1: word(&mut input)? as i32,
                    dst_y1: word(&mut input)? as i32,
                    mask: word(&mut input)?,
                    filter: word(&mut input)?,
                },
                103 => Command::RenderbufferStorageMultisample {
                    id: word(&mut input)?,
                    samples: word(&mut input)?,
                    format: word(&mut input)?,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                104 => Command::VertexAttribIPointer {
                    index: word(&mut input)?,
                    buffer: word(&mut input)?,
                    size: word(&mut input)?,
                    kind: word(&mut input)?,
                    stride: word(&mut input)?,
                    offset: word(&mut input)?,
                },
                105 => Command::ReadBuffer(word(&mut input)?),
                106 => Command::BindFramebufferTarget {
                    target: word(&mut input)?,
                    id: word(&mut input)?,
                },
                107 => Command::CreateQuery(word(&mut input)?),
                108 => Command::DeleteQuery(word(&mut input)?),
                109 => Command::IsQuery(word(&mut input)?),
                110 => Command::BeginQuery {
                    target: word(&mut input)?,
                    id: word(&mut input)?,
                },
                111 => Command::EndQuery(word(&mut input)?),
                112 => Command::QueryParameter {
                    id: word(&mut input)?,
                    pname: word(&mut input)?,
                },
                113 => Command::CreateSampler(word(&mut input)?),
                114 => Command::DeleteSampler(word(&mut input)?),
                115 => Command::IsSampler(word(&mut input)?),
                116 => Command::BindSampler {
                    unit: word(&mut input)?,
                    id: word(&mut input)?,
                },
                117 => Command::SamplerParameter {
                    id: word(&mut input)?,
                    pname: word(&mut input)?,
                    value: word(&mut input)?,
                    is_float: word(&mut input)? != 0,
                },
                118 => Command::SamplerParameterQuery {
                    id: word(&mut input)?,
                    pname: word(&mut input)?,
                },
                119 => Command::CreateSync(word(&mut input)?),
                120 => Command::DeleteSync(word(&mut input)?),
                121 => Command::IsSync(word(&mut input)?),
                122 => Command::ClientWaitSync {
                    id: word(&mut input)?,
                    flags: word(&mut input)?,
                    timeout_lo: word(&mut input)?,
                    timeout_hi: word(&mut input)?,
                },
                123 => Command::SyncParameter {
                    id: word(&mut input)?,
                    pname: word(&mut input)?,
                },
                124 => Command::WaitSync(word(&mut input)?),
                125 => {
                    let id = word(&mut input)?;
                    let target = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_BUFFER_BYTES, "buffer upload too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    Command::TargetBufferData { id, target, data }
                }
                126 => Command::BindBufferBase {
                    target: word(&mut input)?,
                    index: word(&mut input)?,
                    id: word(&mut input)?,
                },
                127 => Command::BindBufferRange {
                    target: word(&mut input)?,
                    index: word(&mut input)?,
                    id: word(&mut input)?,
                    offset: word(&mut input)?,
                    size: word(&mut input)?,
                },
                128 => {
                    let program = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= 256, "uniform block name too long");
                    let mut name = vec![0; length];
                    input.read_exact(&mut name)?;
                    Command::UniformBlockIndex {
                        program,
                        name: String::from_utf8(name)?,
                    }
                }
                129 => Command::UniformBlockBinding {
                    program: word(&mut input)?,
                    index: word(&mut input)?,
                    binding: word(&mut input)?,
                },
                130 => Command::ActiveUniformBlockParameter {
                    program: word(&mut input)?,
                    index: word(&mut input)?,
                    pname: word(&mut input)?,
                },
                131 => {
                    let program = word(&mut input)?;
                    let count = word(&mut input)? as usize;
                    ensure!((1..=64).contains(&count), "invalid uniform name count");
                    let mut names = Vec::with_capacity(count);
                    for _ in 0..count {
                        let length = word(&mut input)? as usize;
                        ensure!(length <= 256, "uniform name too long");
                        let mut name = vec![0; length];
                        input.read_exact(&mut name)?;
                        names.push(String::from_utf8(name)?);
                    }
                    Command::UniformIndices { program, names }
                }
                132 => {
                    let program = word(&mut input)?;
                    let pname = word(&mut input)?;
                    let count = word(&mut input)? as usize;
                    ensure!((1..=64).contains(&count), "invalid uniform index count");
                    let mut indices = Vec::with_capacity(count);
                    for _ in 0..count {
                        indices.push(word(&mut input)?);
                    }
                    Command::ActiveUniforms { program, pname, indices }
                }
                133 => Command::CreateTransformFeedback(word(&mut input)?),
                134 => Command::DeleteTransformFeedback(word(&mut input)?),
                135 => Command::IsTransformFeedback(word(&mut input)?),
                136 => Command::BindTransformFeedback(word(&mut input)?),
                137 => Command::BeginTransformFeedback(word(&mut input)?),
                138 => Command::EndTransformFeedback,
                139 => Command::PauseTransformFeedback,
                140 => Command::ResumeTransformFeedback,
                141 => {
                    let program = word(&mut input)?;
                    let buffer_mode = word(&mut input)?;
                    let count = word(&mut input)? as usize;
                    ensure!(count <= 64, "invalid varying count");
                    let mut names = Vec::with_capacity(count);
                    for _ in 0..count {
                        let length = word(&mut input)? as usize;
                        ensure!(length <= 256, "varying name too long");
                        let mut name = vec![0; length];
                        input.read_exact(&mut name)?;
                        names.push(String::from_utf8(name)?);
                    }
                    Command::TransformFeedbackVaryings { program, buffer_mode, names }
                }
                142 => Command::TransformFeedbackVarying {
                    program: word(&mut input)?,
                    index: word(&mut input)?,
                },
                143 => Command::UniformBlockName {
                    program: word(&mut input)?,
                    index: word(&mut input)?,
                },
                144 => Command::FramebufferTexture2DAttachment {
                    attachment: word(&mut input)?,
                    textarget: word(&mut input)?,
                    texture: word(&mut input)?,
                    level: word(&mut input)?,
                },
                145 => Command::FramebufferTextureLayer {
                    attachment: word(&mut input)?,
                    texture: word(&mut input)?,
                    level: word(&mut input)?,
                    layer: word(&mut input)?,
                },
                146 => Command::BindTextureTarget {
                    unit: word(&mut input)?,
                    target: word(&mut input)?,
                    id: word(&mut input)?,
                },
                147 => Command::TexStorage2D {
                    unit: word(&mut input)?,
                    levels: word(&mut input)?,
                    internalformat: word(&mut input)?,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                },
                148 => Command::TexStorage3D {
                    unit: word(&mut input)?,
                    target: word(&mut input)?,
                    levels: word(&mut input)?,
                    internalformat: word(&mut input)?,
                    width: word(&mut input)?,
                    height: word(&mut input)?,
                    depth: word(&mut input)?,
                },
                149 => {
                    let unit = word(&mut input)?;
                    let target = word(&mut input)?;
                    let level = word(&mut input)?;
                    let internalformat = word(&mut input)?;
                    let width = word(&mut input)?;
                    let height = word(&mut input)?;
                    let depth = word(&mut input)?;
                    let format = word(&mut input)?;
                    let kind = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_BUFFER_BYTES, "texture upload too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    Command::TexImage3D { unit, target, level, internalformat, width, height, depth, format, kind, data }
                }
                150 => {
                    let unit = word(&mut input)?;
                    let target = word(&mut input)?;
                    let level = word(&mut input)?;
                    let x = word(&mut input)?;
                    let y = word(&mut input)?;
                    let z = word(&mut input)?;
                    let width = word(&mut input)?;
                    let height = word(&mut input)?;
                    let depth = word(&mut input)?;
                    let format = word(&mut input)?;
                    let kind = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_BUFFER_BYTES, "texture upload too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    Command::TexSubImage3D { unit, target, level, x, y, z, width, height, depth, format, kind, data }
                }
                151 => Command::TextureParameterTarget {
                    unit: word(&mut input)?,
                    target: word(&mut input)?,
                    pname: word(&mut input)?,
                    value: word(&mut input)?,
                },
                152 => Command::GenerateMipmapTarget {
                    unit: word(&mut input)?,
                    target: word(&mut input)?,
                },
                98 => {
                    let count = word(&mut input)? as usize;
                    ensure!((1..=16).contains(&count), "invalid draw buffer count");
                    let mut buffers = Vec::with_capacity(count);
                    for _ in 0..count {
                        buffers.push(word(&mut input)?);
                    }
                    Command::DrawBuffers(buffers)
                }
                99 => {
                    let unit = word(&mut input)?;
                    let level = word(&mut input)?;
                    let format = word(&mut input)?;
                    let width = word(&mut input)?;
                    let height = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_TEXTURE_UPLOAD_BYTES, "compressed texture too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    Command::CompressedTextureImage2D { unit, level, format, width, height, data }
                }
                100 => {
                    let unit = word(&mut input)?;
                    let level = word(&mut input)?;
                    let x = word(&mut input)? as i32;
                    let y = word(&mut input)? as i32;
                    let width = word(&mut input)?;
                    let height = word(&mut input)?;
                    let format = word(&mut input)?;
                    let length = word(&mut input)? as usize;
                    ensure!(length <= MAX_TEXTURE_UPLOAD_BYTES, "compressed texture too large");
                    let mut data = vec![0; length];
                    input.read_exact(&mut data)?;
                    Command::CompressedTextureSubImage2D { unit, level, x, y, width, height, format, data }
                }
                _ => bail!("unknown graphics command"),
            });
        }
        ensure!(
            input.position() as usize == bytes.len(),
            "trailing graphics request bytes"
        );
        let batch = Self {
            width,
            height,
            commands,
        };
        batch.readback_bytes()?;
        Ok(batch)
    }
    pub fn pixel_bytes(&self) -> Result<usize> {
        ensure!(
            (1..=4096).contains(&self.width) && (1..=4096).contains(&self.height),
            "invalid graphics dimensions"
        );
        (self.width as usize)
            .checked_mul(self.height as usize)
            .and_then(|n| n.checked_mul(4))
            .context("graphics dimensions overflow")
    }
    pub fn readback_bytes(&self) -> Result<usize> {
        let pixels = self.pixel_bytes()?;
        ensure!(
            (1..=64).contains(&self.commands.len()),
            "invalid graphics command count"
        );
        let mut total = 0usize;
        for command in &self.commands {
            match command {
                Command::Clear(color) | Command::ClearColor(color) => ensure!(
                    color.iter().all(|value| value.is_finite()),
                    "nonfinite graphics color"
                ),
                Command::ReadPixels | Command::ReadDrawingBuffer => {
                    total = total
                        .checked_add(pixels)
                        .context("graphics readback overflow")?
                }
                Command::CreateShader { id, kind } => ensure!(
                    *id != 0 && matches!(*kind, 0x8b31 | 0x8b30),
                    "invalid shader creation"
                ),
                Command::ShaderSource { id, source } => ensure!(
                    *id != 0 && source.len() <= MAX_SHADER_SOURCE_BYTES,
                    "invalid shader source"
                ),
                Command::CompileShader(id)
                | Command::DeleteShader(id)
                | Command::CreateProgram(id)
                | Command::LinkProgram(id)
                | Command::DeleteProgram(id)
                | Command::CreateBuffer(id)
                | Command::DeleteBuffer(id)
                | Command::CreateTexture(id)
                | Command::DeleteTexture(id)
                | Command::CreateFramebuffer(id)
                | Command::DeleteFramebuffer(id)
                | Command::CreateDepthBuffer(id)
                | Command::DeleteDepthBuffer(id) => {
                    ensure!(*id != 0, "invalid graphics handle")
                }
                Command::AttachShader { program, shader }
                | Command::DetachShader { program, shader } => {
                    ensure!(*program != 0 && *shader != 0, "invalid graphics handle");
                }
                Command::ShaderStatus(id) | Command::ProgramStatus(id) => {
                    ensure!(*id != 0, "invalid graphics handle");
                    total += 4;
                }
                Command::FramebufferStatus | Command::GetError
                | Command::IsVertexArray(_)
                | Command::FramebufferAttachmentParameter { .. }
                | Command::RenderbufferParameter { .. } => total += 4,
                Command::BindFramebuffer(_)
                | Command::FramebufferTexture2D(_)
                | Command::FramebufferDepthBuffer(_)
                | Command::DepthTest(_)
                | Command::Blend(_)
                | Command::ScissorTest(_)
                | Command::ColorMask(_)
                | Command::Cull(_)
                | Command::DepthMask(_) => {}
                Command::CullFace(value) => ensure!(
                    matches!(value, 0x0404 | 0x0405 | 0x0408),
                    "invalid cull face"
                ),
                Command::FrontFace(value) => {
                    ensure!(matches!(value, 0x0900 | 0x0901), "invalid front face")
                }
                Command::DepthBufferStorage { id, width, height } => {
                    ensure!(*id != 0, "invalid depth buffer handle");
                    depth_storage_bytes(*width, *height)?;
                }
                Command::DepthFunc(value) => ensure!(
                    (0x0200..=0x0207).contains(value),
                    "invalid depth comparison"
                ),
                Command::ClearDepth(value) | Command::DepthClearValue(value) => {
                    ensure!(value.is_finite(), "nonfinite clear depth")
                }
                Command::ClearMask(_) | Command::ResetDrawingBuffer => {}
                Command::ReadPixelsRect { width, height, .. } => {
                    ensure!(
                        *width <= 4096 && *height <= 4096,
                        "readback dimensions exceed budget"
                    );
                    total += *width as usize * *height as usize * 4;
                }
                Command::GetParameter(_) => total += 264,
                Command::CurrentVertexAttrib(_) => total += 16,
                Command::VertexAttribValue { .. } => {},
                Command::GetAttribLocation { program, name }
                | Command::GetUniformLocation { program, name }
                | Command::UniformFloat { program, name, .. }
                | Command::UniformInt { program, name, .. } => {
                    ensure!(
                        *program != 0
                            && name.len() <= 256
                            && name.is_ascii()
                            && !name.contains('\0'),
                        "invalid graphics name"
                    );
                    let shape = match command {
                        Command::UniformFloat {
                            components, value, ..
                        } => Some((*components, value.len())),
                        Command::UniformInt {
                            components, value, ..
                        } => Some((*components, value.len())),
                        _ => None,
                    };
                    if let Some((components, length)) = shape {
                        ensure!(
                            (1..=4).contains(&components)
                                && length > 0
                                && length <= MAX_MATRIX_COMPONENTS
                                && length.is_multiple_of(components as usize),
                            "invalid uniform payload"
                        );
                    } else {
                        total += 4;
                    }
                }
                Command::ProgramParameter { id, .. } | Command::ShaderParameter { id, .. } => {
                    ensure!(*id != 0, "invalid graphics handle");
                    total += 4;
                }
                Command::ActiveInfo { program, .. } => {
                    ensure!(*program != 0, "invalid graphics handle");
                    total += 268;
                }
                Command::ShaderPrecision { .. } => total += 12,
                Command::Resize { width, height } => {
                    ensure!(
                        self.commands.len() == 1
                            && (1..=4096).contains(width)
                            && (1..=4096).contains(height),
                        "invalid graphics resize"
                    );
                }
                Command::BlendFuncSeparate {
                    src_rgb,
                    dst_rgb,
                    src_alpha,
                    dst_alpha,
                } => {
                    validate_blend_factors(*src_rgb, *dst_rgb, *src_alpha, *dst_alpha)?;
                }
                Command::BlendEquationSeparate { rgb, alpha } => {
                    validate_blend_equations(*rgb, *alpha)?;
                }
                Command::BlendColor(value) => {
                    ensure!(value.iter().all(|v| v.is_finite()), "nonfinite blend color")
                }
                Command::ShaderInfoLog(id) | Command::ProgramInfoLog(id) => {
                    ensure!(*id != 0, "invalid graphics handle");
                    total += 4104;
                }
                Command::UseProgram(_) | Command::EnableVertexAttrib { .. }
                | Command::VertexAttribPointerTyped { .. }
                | Command::RenderbufferStorage { .. }
                | Command::FramebufferRenderbuffer { .. }
                | Command::Capability { .. } | Command::ClearStencil(_)
                | Command::StencilFunc { .. } | Command::StencilMask { .. } | Command::StencilOp { .. } => {}
                Command::BindAttribLocation { program, name, .. } => {
                    ensure!(
                        *program != 0
                            && name.len() <= 256
                            && name.is_ascii()
                            && !name.contains('\0'),
                        "invalid attribute name or program"
                    );
                }
                Command::BufferData { id, data } | Command::IndexBufferData { id, data }
                | Command::BufferSubData { id, data, .. } => {
                    ensure!(
                        *id != 0 && data.len() <= MAX_BUFFER_BYTES,
                        "invalid buffer upload"
                    );
                }
                Command::TargetBufferData { id, target, data } => {
                    ensure!(
                        *id != 0
                            && data.len() <= MAX_BUFFER_BYTES
                            && matches!(
                                *target,
                                0x8892 | 0x8893 | 0x8a11 | 0x8c8e | 0x8f36 | 0x8f37 | 0x88eb
                                    | 0x88ec
                            ),
                        "invalid buffer upload"
                    );
                }
                Command::BindBufferBase { target, index, .. }
                | Command::BindBufferRange { target, index, .. } => {
                    ensure!(
                        matches!(*target, 0x8a11 | 0x8c8e) && *index <= 255,
                        "invalid indexed buffer binding"
                    );
                }
                Command::UniformBlockIndex { program, name } => {
                    ensure!(
                        *program != 0 && name.len() <= 256 && name.is_ascii(),
                        "invalid uniform block name"
                    );
                    total += 4;
                }
                Command::UniformBlockBinding { program, .. } => {
                    ensure!(*program != 0, "invalid program handle");
                }
                Command::ActiveUniformBlockParameter { program, pname, .. } => {
                    ensure!(
                        *program != 0
                            && matches!(
                                *pname,
                                0x8a3f | 0x8a40 | 0x8a41 | 0x8a42 | 0x8a43 | 0x8a44 | 0x8a46
                            ),
                        "invalid uniform block parameter"
                    );
                    total += 264;
                }
                Command::UniformIndices { program, names } => {
                    ensure!(
                        *program != 0
                            && (1..=64).contains(&names.len())
                            && names.iter().all(|name| name.len() <= 256 && name.is_ascii()),
                        "invalid uniform names"
                    );
                    total += 264;
                }
                Command::ActiveUniforms { program, pname, indices } => {
                    ensure!(
                        *program != 0
                            && (1..=64).contains(&indices.len())
                            && matches!(
                                *pname,
                                0x8a37 | 0x8a38 | 0x8a3a | 0x8a3b | 0x8a3c | 0x8a3d | 0x8a3e
                            ),
                        "invalid active uniforms query"
                    );
                    total += 264;
                }
                Command::CreateTransformFeedback(id)
                | Command::DeleteTransformFeedback(id) => {
                    ensure!(*id != 0, "invalid transform feedback handle")
                }
                Command::IsTransformFeedback(_) => total += 4,
                Command::BindTransformFeedback(_)
                | Command::EndTransformFeedback
                | Command::PauseTransformFeedback
                | Command::ResumeTransformFeedback => {}
                Command::BeginTransformFeedback(mode) => {
                    ensure!(matches!(*mode, 0 | 1 | 4), "invalid transform feedback mode");
                }
                Command::TransformFeedbackVaryings { program, buffer_mode, names } => {
                    ensure!(
                        *program != 0
                            && matches!(*buffer_mode, 0x8c8c | 0x8c8d)
                            && names.len() <= 64
                            && names.iter().all(|name| name.len() <= 256 && name.is_ascii()),
                        "invalid transform feedback varyings"
                    );
                }
                Command::TransformFeedbackVarying { program, .. } => {
                    ensure!(*program != 0, "invalid program handle");
                    total += 268;
                }
                Command::UniformBlockName { program, .. } => {
                    ensure!(*program != 0, "invalid program handle");
                    total += 264;
                }
                Command::FramebufferTexture2DAttachment { attachment, textarget, level, .. } => {
                    ensure!(
                        (0x8ce0..=0x8ce7).contains(attachment)
                            && (*textarget == 0x0de1 || (0x8515..=0x851a).contains(textarget))
                            && *level <= 16,
                        "invalid framebuffer texture attachment"
                    );
                }
                Command::FramebufferTextureLayer { attachment, level, layer, .. } => {
                    ensure!(
                        (0x8ce0..=0x8ce7).contains(attachment) && *level <= 16 && *layer <= 2048,
                        "invalid framebuffer texture layer"
                    );
                }
                Command::BindTextureTarget { target, .. }
                | Command::GenerateMipmapTarget { target, .. } => {
                    ensure!(matches!(*target, 0x806f | 0x8c1a), "invalid texture target");
                }
                Command::TexStorage2D { levels, width, height, .. } => {
                    ensure!(
                        *levels >= 1 && *levels <= 16 && *width <= 4096 && *height <= 4096,
                        "invalid texture storage"
                    );
                }
                Command::TexStorage3D { target, levels, width, height, depth, .. } => {
                    ensure!(
                        matches!(*target, 0x806f | 0x8c1a)
                            && *levels >= 1 && *levels <= 16
                            && *width <= 4096 && *height <= 4096 && *depth <= 2048,
                        "invalid texture storage"
                    );
                }
                Command::TexImage3D { target, level, width, height, depth, data, .. }
                | Command::TexSubImage3D { target, level, width, height, depth, data, .. } => {
                    ensure!(
                        matches!(*target, 0x806f | 0x8c1a)
                            && *level <= 16
                            && *width <= 4096 && *height <= 4096 && *depth <= 2048
                            && data.len() <= MAX_BUFFER_BYTES,
                        "invalid texture image"
                    );
                }
                Command::TextureParameterTarget { target, pname, .. } => {
                    ensure!(
                        matches!(*target, 0x0de1 | 0x806f | 0x8c1a)
                            && matches!(*pname, 0x2800..=0x2803 | 0x8072 | 0x813a | 0x813b | 0x813c | 0x813d | 0x884c | 0x884d | 0x84fe),
                        "invalid texture parameter"
                    );
                }
                Command::VertexAttribPointer {
                    buffer,
                    size,
                    stride,
                    offset,
                    ..
                } => {
                    ensure!(
                        *buffer != 0
                            && (1..=4).contains(size)
                            && *stride <= 255
                            && stride.is_multiple_of(4)
                            && offset.is_multiple_of(4),
                        "invalid float attribute format"
                    );
                }
                Command::DrawArrays { mode, first, count } => {
                    ensure!(
                        *mode <= 6 && *first <= i32::MAX as u32 && *count <= i32::MAX as u32,
                        "invalid draw range or mode"
                    );
                }
                Command::DrawElements {
                    buffer,
                    mode,
                    count,
                    kind,
                    offset,
                } => {
                    ensure!(
                        *buffer != 0
                            && *mode <= 6
                            && *count <= i32::MAX as u32
                            && matches!(*kind, 0x1401 | 0x1403 | 0x1405),
                        "invalid indexed draw"
                    );
                    ensure!(
                        (*kind != 0x1403 || offset.is_multiple_of(2))
                            && (*kind != 0x1405 || offset.is_multiple_of(4)),
                        "unaligned index offset"
                    );
                }
                Command::DrawArraysInstanced {
                    mode,
                    first,
                    count,
                    instances,
                } => {
                    ensure!(
                        *mode <= 6
                            && *first <= i32::MAX as u32
                            && *count <= i32::MAX as u32
                            && *instances <= i32::MAX as u32,
                        "invalid instanced draw range or mode"
                    );
                }
                Command::DrawElementsInstanced {
                    buffer,
                    mode,
                    count,
                    kind,
                    offset,
                    instances,
                } => {
                    ensure!(
                        *buffer != 0
                            && *mode <= 6
                            && *count <= i32::MAX as u32
                            && *instances <= i32::MAX as u32
                            && matches!(*kind, 0x1401 | 0x1403 | 0x1405),
                        "invalid instanced indexed draw"
                    );
                    ensure!(
                        (*kind != 0x1403 || offset.is_multiple_of(2))
                            && (*kind != 0x1405 || offset.is_multiple_of(4)),
                        "unaligned index offset"
                    );
                }
                Command::VertexAttribDivisor { index, .. } => {
                    ensure!(*index < 16, "invalid attribute index");
                }
                Command::CreateVertexArray(id) | Command::DeleteVertexArray(id) => {
                    ensure!(*id != 0, "invalid vertex array handle");
                }
                Command::BindVertexArray(_) => {}
                Command::RequestExtension(code) => {
                    ensure!(*code <= 23, "invalid extension code");
                    total += 4;
                }
                Command::BlitFramebuffer { mask, filter, .. } => {
                    ensure!(
                        mask & !0x4500 == 0 && matches!(*filter, 0x2600 | 0x2601),
                        "invalid blit parameters"
                    );
                }
                Command::RenderbufferStorageMultisample { id, samples, width, height, .. } => {
                    ensure!(*id != 0 && *samples <= 64, "invalid multisample renderbuffer");
                    depth_storage_bytes(*width, *height)?;
                }
                Command::VertexAttribIPointer { index, size, kind, .. } => {
                    ensure!(
                        *index < 16
                            && (1..=4).contains(size)
                            && matches!(*kind, 0x1400 | 0x1401 | 0x1402 | 0x1403 | 0x1404 | 0x1405),
                        "invalid integer attribute pointer"
                    );
                }
                Command::ReadBuffer(src) => {
                    ensure!(
                        matches!(*src, 0 | 0x0404 | 0x0405 | 0x8ce0..=0x8cef),
                        "invalid read buffer"
                    );
                }
                Command::BindFramebufferTarget { target, .. } => {
                    ensure!(
                        matches!(*target, 0x8d40 | 0x8ca8 | 0x8ca9),
                        "invalid framebuffer target"
                    );
                }
                Command::CreateQuery(id)
                | Command::DeleteQuery(id)
                | Command::CreateSampler(id)
                | Command::DeleteSampler(id)
                | Command::CreateSync(id)
                | Command::DeleteSync(id)
                | Command::WaitSync(id) => {
                    ensure!(*id != 0, "invalid graphics handle")
                }
                Command::IsQuery(_)
                | Command::IsSampler(_)
                | Command::IsSync(_) => total += 4,
                Command::BeginQuery { target, id } => {
                    ensure!(
                        *id != 0
                            && matches!(*target, 0x8c2f | 0x8d6a | 0x8c88),
                        "invalid query target"
                    );
                }
                Command::EndQuery(target) => {
                    ensure!(
                        matches!(*target, 0x8c2f | 0x8d6a | 0x8c88),
                        "invalid query target"
                    );
                }
                Command::QueryParameter { id, pname } => {
                    ensure!(
                        *id != 0 && matches!(*pname, 0x8866 | 0x8867),
                        "invalid query parameter"
                    );
                    total += 4;
                }
                Command::BindSampler { unit, .. } => {
                    ensure!(*unit <= 255, "invalid sampler unit");
                }
                Command::SamplerParameter { id, pname, .. }
                | Command::SamplerParameterQuery { id, pname } => {
                    ensure!(
                        *id != 0
                            && matches!(
                                *pname,
                                0x2800 | 0x2801 | 0x2802 | 0x2803 | 0x8072 | 0x813a | 0x813b
                                    | 0x884c | 0x884d
                            ),
                        "invalid sampler parameter"
                    );
                    if matches!(command, Command::SamplerParameterQuery { .. }) {
                        total += 4;
                    }
                }
                Command::ClientWaitSync { id, flags, .. } => {
                    ensure!(*id != 0 && *flags <= 1, "invalid sync wait");
                    total += 4;
                }
                Command::SyncParameter { id, pname } => {
                    ensure!(
                        *id != 0 && matches!(*pname, 0x9112 | 0x9113 | 0x9114 | 0x9115),
                        "invalid sync parameter"
                    );
                    total += 4;
                }
                Command::DrawBuffers(buffers) => {
                    ensure!(
                        (1..=16).contains(&buffers.len())
                            && buffers
                                .iter()
                                .all(|value| matches!(*value, 0 | 0x0404 | 0x0405 | 0x8ce0..=0x8cef)),
                        "invalid draw buffers"
                    );
                }
                Command::CompressedTextureImage2D {
                    level,
                    format,
                    width,
                    height,
                    data,
                    ..
                } => {
                    ensure!(
                        *level <= 16 && compressed_format(*format) && data.len() <= MAX_TEXTURE_UPLOAD_BYTES,
                        "invalid compressed texture upload"
                    );
                    texture_storage_bytes(*width, *height)?;
                }
                Command::CompressedTextureSubImage2D {
                    level,
                    format,
                    data,
                    ..
                } => {
                    ensure!(
                        *level <= 16 && compressed_format(*format) && data.len() <= MAX_TEXTURE_UPLOAD_BYTES,
                        "invalid compressed texture upload"
                    );
                }
                Command::BindTexture2D { .. } | Command::GenerateMipmap(_) => {}
                Command::TextureAllocate2D { width, height, .. } => {
                    texture_storage_bytes(*width, *height)?;
                }
                Command::TextureSubImage2D {
                    width,
                    height,
                    data,
                    ..
                }
                | Command::TextureImage2D {
                    width,
                    height,
                    data,
                    ..
                } => {
                    ensure!(
                        data.len() == texture_upload_bytes(*width, *height)?,
                        "texture byte count mismatch"
                    );
                }
                Command::TextureParameter { pname, .. } => {
                    ensure!(
                        matches!(*pname, 0x2800..=0x2803),
                        "unsupported texture parameter"
                    );
                }
                Command::Uniform1i { program, name, .. }
                | Command::Uniform4f { program, name, .. }
                | Command::UniformMatrix { program, name, .. } => {
                    ensure!(
                        *program != 0
                            && name.len() <= 256
                            && name.is_ascii()
                            && !name.contains('\0'),
                        "invalid uniform name or program"
                    );
                    if let Command::UniformMatrix {
                        dimension,
                        transpose,
                        value,
                        ..
                    } = command
                    {
                        matrix_count(*dimension, *transpose, value.len())?;
                    }
                }
                Command::Viewport { width, height, .. }
                | Command::Scissor { width, height, .. } => {
                    ensure!(
                        *width <= i32::MAX as u32 && *height <= i32::MAX as u32,
                        "invalid viewport dimensions"
                    );
                }
            }
        }
        ensure!(
            total <= MAX_READBACK_BYTES,
            "graphics readback budget exceeded"
        );
        Ok(total)
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.readback_bytes()?;
        let mut bytes = b"OGL1".to_vec();
        bytes.extend(self.width.to_le_bytes());
        bytes.extend(self.height.to_le_bytes());
        bytes.extend((self.commands.len() as u16).to_le_bytes());
        for command in &self.commands {
            match command {
                Command::Clear(color) => {
                    bytes.push(1);
                    for value in color {
                        bytes.extend(value.to_le_bytes());
                    }
                }
                Command::ReadPixels => bytes.push(2),
                Command::CreateShader { id, kind } => {
                    bytes.push(3);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(kind.to_le_bytes());
                }
                Command::ShaderSource { id, source } => {
                    bytes.push(4);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend((source.len() as u32).to_le_bytes());
                    bytes.extend(source.as_bytes());
                }
                Command::CompileShader(id) => {
                    bytes.push(5);
                    bytes.extend(id.to_le_bytes());
                }
                Command::ShaderStatus(id) => {
                    bytes.push(6);
                    bytes.extend(id.to_le_bytes());
                }
                Command::DeleteShader(id) => {
                    bytes.push(7);
                    bytes.extend(id.to_le_bytes());
                }
                Command::ShaderInfoLog(id) => {
                    bytes.push(8);
                    bytes.extend(id.to_le_bytes());
                }
                Command::CreateProgram(id)
                | Command::LinkProgram(id)
                | Command::ProgramStatus(id)
                | Command::ProgramInfoLog(id)
                | Command::DeleteProgram(id)
                | Command::UseProgram(id)
                | Command::CreateBuffer(id)
                | Command::DeleteBuffer(id) => {
                    bytes.push(match command {
                        Command::CreateProgram(_) => 9,
                        Command::LinkProgram(_) => 12,
                        Command::ProgramStatus(_) => 13,
                        Command::ProgramInfoLog(_) => 14,
                        Command::DeleteProgram(_) => 15,
                        Command::UseProgram(_) => 16,
                        Command::CreateBuffer(_) => 18,
                        _ => 20,
                    });
                    bytes.extend(id.to_le_bytes());
                }
                Command::AttachShader { program, shader }
                | Command::DetachShader { program, shader } => {
                    bytes.push(if matches!(command, Command::AttachShader { .. }) {
                        10
                    } else {
                        11
                    });
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(shader.to_le_bytes());
                }
                Command::BindAttribLocation {
                    program,
                    index,
                    name,
                } => {
                    bytes.push(17);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                    bytes.extend((name.len() as u32).to_le_bytes());
                    bytes.extend(name.as_bytes());
                }
                Command::BufferData { id, data } | Command::IndexBufferData { id, data } => {
                    bytes.push(if matches!(command, Command::BufferData { .. }) {
                        19
                    } else {
                        31
                    });
                    bytes.extend(id.to_le_bytes());
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::VertexAttribPointer {
                    index,
                    buffer,
                    size,
                    stride,
                    offset,
                } => {
                    bytes.push(21);
                    for word in [index, buffer, size, stride, offset] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::VertexAttribPointerTyped { index, buffer, size, kind, normalized, stride, offset } => {
                    bytes.push(83);
                    for word in [*index, *buffer, *size, *kind, u32::from(*normalized), *stride, *offset] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::EnableVertexAttrib { index, enabled } => {
                    bytes.push(22);
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(u32::from(*enabled).to_le_bytes());
                }
                Command::DrawArrays { mode, first, count } => {
                    bytes.push(23);
                    for word in [mode, first, count] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::DrawElements {
                    buffer,
                    mode,
                    count,
                    kind,
                    offset,
                } => {
                    bytes.push(32);
                    for word in [buffer, mode, count, kind, offset] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::DrawArraysInstanced {
                    mode,
                    first,
                    count,
                    instances,
                } => {
                    bytes.push(91);
                    for word in [mode, first, count, instances] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::DrawElementsInstanced {
                    buffer,
                    mode,
                    count,
                    kind,
                    offset,
                    instances,
                } => {
                    bytes.push(92);
                    for word in [buffer, mode, count, kind, offset, instances] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::VertexAttribDivisor { index, divisor } => {
                    bytes.push(93);
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(divisor.to_le_bytes());
                }
                Command::CreateVertexArray(id) => {
                    bytes.push(94);
                    bytes.extend(id.to_le_bytes());
                }
                Command::BindVertexArray(id) => {
                    bytes.push(95);
                    bytes.extend(id.to_le_bytes());
                }
                Command::DeleteVertexArray(id) => {
                    bytes.push(96);
                    bytes.extend(id.to_le_bytes());
                }
                Command::IsVertexArray(id) => {
                    bytes.push(97);
                    bytes.extend(id.to_le_bytes());
                }
                Command::RequestExtension(code) => {
                    bytes.push(101);
                    bytes.extend(code.to_le_bytes());
                }
                Command::BlitFramebuffer { src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter } => {
                    bytes.push(102);
                    for word in [src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend(mask.to_le_bytes());
                    bytes.extend(filter.to_le_bytes());
                }
                Command::RenderbufferStorageMultisample { id, samples, format, width, height } => {
                    bytes.push(103);
                    for word in [id, samples, format, width, height] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::VertexAttribIPointer { index, buffer, size, kind, stride, offset } => {
                    bytes.push(104);
                    for word in [index, buffer, size, kind, stride, offset] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::ReadBuffer(src) => {
                    bytes.push(105);
                    bytes.extend(src.to_le_bytes());
                }
                Command::BindFramebufferTarget { target, id } => {
                    bytes.push(106);
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::CreateQuery(id) => {
                    bytes.push(107);
                    bytes.extend(id.to_le_bytes());
                }
                Command::DeleteQuery(id) => {
                    bytes.push(108);
                    bytes.extend(id.to_le_bytes());
                }
                Command::IsQuery(id) => {
                    bytes.push(109);
                    bytes.extend(id.to_le_bytes());
                }
                Command::BeginQuery { target, id } => {
                    bytes.push(110);
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::EndQuery(target) => {
                    bytes.push(111);
                    bytes.extend(target.to_le_bytes());
                }
                Command::QueryParameter { id, pname } => {
                    bytes.push(112);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::CreateSampler(id) => {
                    bytes.push(113);
                    bytes.extend(id.to_le_bytes());
                }
                Command::DeleteSampler(id) => {
                    bytes.push(114);
                    bytes.extend(id.to_le_bytes());
                }
                Command::IsSampler(id) => {
                    bytes.push(115);
                    bytes.extend(id.to_le_bytes());
                }
                Command::BindSampler { unit, id } => {
                    bytes.push(116);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::SamplerParameter { id, pname, value, is_float } => {
                    bytes.push(117);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                    bytes.extend(value.to_le_bytes());
                    bytes.extend(u32::from(*is_float).to_le_bytes());
                }
                Command::SamplerParameterQuery { id, pname } => {
                    bytes.push(118);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::CreateSync(id) => {
                    bytes.push(119);
                    bytes.extend(id.to_le_bytes());
                }
                Command::DeleteSync(id) => {
                    bytes.push(120);
                    bytes.extend(id.to_le_bytes());
                }
                Command::IsSync(id) => {
                    bytes.push(121);
                    bytes.extend(id.to_le_bytes());
                }
                Command::ClientWaitSync { id, flags, timeout_lo, timeout_hi } => {
                    bytes.push(122);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(flags.to_le_bytes());
                    bytes.extend(timeout_lo.to_le_bytes());
                    bytes.extend(timeout_hi.to_le_bytes());
                }
                Command::SyncParameter { id, pname } => {
                    bytes.push(123);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::WaitSync(id) => {
                    bytes.push(124);
                    bytes.extend(id.to_le_bytes());
                }
                Command::TargetBufferData { id, target, data } => {
                    bytes.push(125);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::BindBufferBase { target, index, id } => {
                    bytes.push(126);
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::BindBufferRange { target, index, id, offset, size } => {
                    bytes.push(127);
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(offset.to_le_bytes());
                    bytes.extend(size.to_le_bytes());
                }
                Command::UniformBlockIndex { program, name } => {
                    bytes.push(128);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend((name.len() as u32).to_le_bytes());
                    bytes.extend(name.as_bytes());
                }
                Command::UniformBlockBinding { program, index, binding } => {
                    bytes.push(129);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(binding.to_le_bytes());
                }
                Command::ActiveUniformBlockParameter { program, index, pname } => {
                    bytes.push(130);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::UniformIndices { program, names } => {
                    bytes.push(131);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend((names.len() as u32).to_le_bytes());
                    for name in names {
                        bytes.extend((name.len() as u32).to_le_bytes());
                        bytes.extend(name.as_bytes());
                    }
                }
                Command::ActiveUniforms { program, pname, indices } => {
                    bytes.push(132);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                    bytes.extend((indices.len() as u32).to_le_bytes());
                    for index in indices {
                        bytes.extend(index.to_le_bytes());
                    }
                }
                Command::CreateTransformFeedback(id) => {
                    bytes.push(133);
                    bytes.extend(id.to_le_bytes());
                }
                Command::DeleteTransformFeedback(id) => {
                    bytes.push(134);
                    bytes.extend(id.to_le_bytes());
                }
                Command::IsTransformFeedback(id) => {
                    bytes.push(135);
                    bytes.extend(id.to_le_bytes());
                }
                Command::BindTransformFeedback(id) => {
                    bytes.push(136);
                    bytes.extend(id.to_le_bytes());
                }
                Command::BeginTransformFeedback(mode) => {
                    bytes.push(137);
                    bytes.extend(mode.to_le_bytes());
                }
                Command::EndTransformFeedback => bytes.push(138),
                Command::PauseTransformFeedback => bytes.push(139),
                Command::ResumeTransformFeedback => bytes.push(140),
                Command::TransformFeedbackVaryings { program, buffer_mode, names } => {
                    bytes.push(141);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(buffer_mode.to_le_bytes());
                    bytes.extend((names.len() as u32).to_le_bytes());
                    for name in names {
                        bytes.extend((name.len() as u32).to_le_bytes());
                        bytes.extend(name.as_bytes());
                    }
                }
                Command::TransformFeedbackVarying { program, index } => {
                    bytes.push(142);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                }
                Command::UniformBlockName { program, index } => {
                    bytes.push(143);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                }
                Command::FramebufferTexture2DAttachment { attachment, textarget, texture, level } => {
                    bytes.push(144);
                    bytes.extend(attachment.to_le_bytes());
                    bytes.extend(textarget.to_le_bytes());
                    bytes.extend(texture.to_le_bytes());
                    bytes.extend(level.to_le_bytes());
                }
                Command::FramebufferTextureLayer { attachment, texture, level, layer } => {
                    bytes.push(145);
                    bytes.extend(attachment.to_le_bytes());
                    bytes.extend(texture.to_le_bytes());
                    bytes.extend(level.to_le_bytes());
                    bytes.extend(layer.to_le_bytes());
                }
                Command::BindTextureTarget { unit, target, id } => {
                    bytes.push(146);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::TexStorage2D { unit, levels, internalformat, width, height } => {
                    bytes.push(147);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(levels.to_le_bytes());
                    bytes.extend(internalformat.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                }
                Command::TexStorage3D { unit, target, levels, internalformat, width, height, depth } => {
                    bytes.push(148);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(levels.to_le_bytes());
                    bytes.extend(internalformat.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                    bytes.extend(depth.to_le_bytes());
                }
                Command::TexImage3D { unit, target, level, internalformat, width, height, depth, format, kind, data } => {
                    bytes.push(149);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(level.to_le_bytes());
                    bytes.extend(internalformat.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                    bytes.extend(depth.to_le_bytes());
                    bytes.extend(format.to_le_bytes());
                    bytes.extend(kind.to_le_bytes());
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::TexSubImage3D { unit, target, level, x, y, z, width, height, depth, format, kind, data } => {
                    bytes.push(150);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(level.to_le_bytes());
                    bytes.extend(x.to_le_bytes());
                    bytes.extend(y.to_le_bytes());
                    bytes.extend(z.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                    bytes.extend(depth.to_le_bytes());
                    bytes.extend(format.to_le_bytes());
                    bytes.extend(kind.to_le_bytes());
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::TextureParameterTarget { unit, target, pname, value } => {
                    bytes.push(151);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                    bytes.extend(value.to_le_bytes());
                }
                Command::GenerateMipmapTarget { unit, target } => {
                    bytes.push(152);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(target.to_le_bytes());
                }
                Command::DrawBuffers(buffers) => {
                    bytes.push(98);
                    bytes.extend((buffers.len() as u32).to_le_bytes());
                    for word in buffers {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::CompressedTextureImage2D {
                    unit,
                    level,
                    format,
                    width,
                    height,
                    data,
                } => {
                    bytes.push(99);
                    for word in [unit, level, format, width, height] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::CompressedTextureSubImage2D {
                    unit,
                    level,
                    x,
                    y,
                    width,
                    height,
                    format,
                    data,
                } => {
                    bytes.push(100);
                    for word in [unit, level] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend(x.to_le_bytes());
                    bytes.extend(y.to_le_bytes());
                    for word in [width, height, format] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::CreateTexture(id) | Command::DeleteTexture(id) => {
                    bytes.push(if matches!(command, Command::CreateTexture(_)) {
                        24
                    } else {
                        28
                    });
                    bytes.extend(id.to_le_bytes());
                }
                Command::BindTexture2D { unit, id } => {
                    bytes.push(25);
                    bytes.extend(unit.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::TextureSubImage2D {
                    unit,
                    width,
                    height,
                    data,
                    ..
                }
                | Command::TextureImage2D {
                    unit,
                    width,
                    height,
                    data,
                } => {
                    if let Command::TextureSubImage2D { x, y, .. } = command {
                        bytes.push(60);
                        bytes.extend(unit.to_le_bytes());
                        bytes.extend(x.to_le_bytes());
                        bytes.extend(y.to_le_bytes());
                    } else {
                        bytes.push(26);
                        bytes.extend(unit.to_le_bytes());
                    }
                    for word in [width, height] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend((data.len() as u32).to_le_bytes());
                    bytes.extend(data);
                }
                Command::GenerateMipmap(unit) => {
                    bytes.push(75);
                    bytes.extend(unit.to_le_bytes());
                }
                Command::TextureAllocate2D {
                    unit,
                    width,
                    height,
                } => {
                    bytes.push(76);
                    for word in [unit, width, height] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::TextureParameter { unit, pname, value } => {
                    bytes.push(27);
                    for word in [unit, pname, value] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::Uniform1i { program, name, .. }
                | Command::Uniform4f { program, name, .. }
                | Command::UniformMatrix { program, name, .. } => {
                    bytes.push(match command {
                        Command::Uniform1i { .. } => 29,
                        Command::Uniform4f { .. } => 30,
                        _ => 34,
                    });
                    bytes.extend(program.to_le_bytes());
                    bytes.extend((name.len() as u32).to_le_bytes());
                    bytes.extend(name.as_bytes());
                    match command {
                        Command::Uniform1i { value, .. } => bytes.extend(value.to_le_bytes()),
                        Command::Uniform4f { value, .. } => {
                            for component in value {
                                bytes.extend(component.to_le_bytes());
                            }
                        }
                        Command::UniformMatrix {
                            dimension,
                            transpose,
                            value,
                            ..
                        } => {
                            bytes.extend(dimension.to_le_bytes());
                            bytes.extend(u32::from(*transpose).to_le_bytes());
                            bytes.extend((value.len() as u32).to_le_bytes());
                            for component in value {
                                bytes.extend(component.to_le_bytes());
                            }
                        }
                        _ => unreachable!(),
                    }
                }
                Command::Viewport {
                    x,
                    y,
                    width,
                    height,
                } => {
                    bytes.push(33);
                    bytes.extend(x.to_le_bytes());
                    bytes.extend(y.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                }
                Command::CreateFramebuffer(id)
                | Command::BindFramebuffer(id)
                | Command::FramebufferTexture2D(id)
                | Command::DeleteFramebuffer(id) => {
                    bytes.push(match command {
                        Command::CreateFramebuffer(_) => 35,
                        Command::BindFramebuffer(_) => 36,
                        Command::FramebufferTexture2D(_) => 37,
                        _ => 39,
                    });
                    bytes.extend(id.to_le_bytes());
                }
                Command::BufferSubData { id, target, offset, data } => {
                    bytes.push(81);
                    for word in [*id, *target, *offset, data.len() as u32] {
                        bytes.extend(word.to_le_bytes());
                    }
                    bytes.extend(data);
                }
                Command::RenderbufferStorage { id, format, width, height } => {
                    bytes.push(84);
                    for word in [id, format, width, height] { bytes.extend(word.to_le_bytes()); }
                }
                Command::FramebufferRenderbuffer { attachment, id } => {
                    bytes.push(85);
                    bytes.extend(attachment.to_le_bytes());
                    bytes.extend(id.to_le_bytes());
                }
                Command::Capability { capability, enabled } => {
                    bytes.push(86); bytes.extend(capability.to_le_bytes()); bytes.extend(u32::from(*enabled).to_le_bytes());
                }
                Command::ClearStencil(value) => { bytes.push(87); bytes.extend(value.to_le_bytes()); }
                Command::StencilFunc { face, function, reference, mask } => {
                    bytes.push(88);
                    for word in [*face, *function, *reference as u32, *mask] { bytes.extend(word.to_le_bytes()); }
                }
                Command::StencilMask { face, mask } => {
                    bytes.push(89); bytes.extend(face.to_le_bytes()); bytes.extend(mask.to_le_bytes());
                }
                Command::StencilOp { face, fail, depth_fail, depth_pass } => {
                    bytes.push(90);
                    for word in [face, fail, depth_fail, depth_pass] { bytes.extend(word.to_le_bytes()); }
                }
                Command::RenderbufferParameter { id, pname } => {
                    bytes.push(82);
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::FramebufferStatus => bytes.push(38),
                Command::FramebufferAttachmentParameter { attachment, pname } => {
                    bytes.push(80);
                    bytes.extend(attachment.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::CreateDepthBuffer(id)
                | Command::FramebufferDepthBuffer(id)
                | Command::DeleteDepthBuffer(id)
                | Command::DepthFunc(id) => {
                    bytes.push(match command {
                        Command::CreateDepthBuffer(_) => 40,
                        Command::FramebufferDepthBuffer(_) => 42,
                        Command::DeleteDepthBuffer(_) => 43,
                        _ => 45,
                    });
                    bytes.extend(id.to_le_bytes());
                }
                Command::DepthBufferStorage { id, width, height } => {
                    bytes.push(41);
                    for word in [id, width, height] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::DepthTest(value) | Command::DepthMask(value) => {
                    bytes.push(if matches!(command, Command::DepthTest(_)) {
                        44
                    } else {
                        46
                    });
                    bytes.extend(u32::from(*value).to_le_bytes());
                }
                Command::ClearDepth(value) => {
                    bytes.push(47);
                    bytes.extend(value.to_le_bytes());
                }
                Command::Blend(value) => {
                    bytes.push(48);
                    bytes.extend(u32::from(*value).to_le_bytes());
                }
                Command::BlendFuncSeparate {
                    src_rgb,
                    dst_rgb,
                    src_alpha,
                    dst_alpha,
                } => {
                    bytes.push(49);
                    for word in [src_rgb, dst_rgb, src_alpha, dst_alpha] {
                        bytes.extend(word.to_le_bytes());
                    }
                }
                Command::BlendEquationSeparate { rgb, alpha } => {
                    bytes.push(50);
                    bytes.extend(rgb.to_le_bytes());
                    bytes.extend(alpha.to_le_bytes());
                }
                Command::BlendColor(value) => {
                    bytes.push(51);
                    for component in value {
                        bytes.extend(component.to_le_bytes());
                    }
                }
                Command::ScissorTest(value) | Command::Cull(value) => {
                    bytes.push(if matches!(command, Command::ScissorTest(_)) {
                        52
                    } else {
                        55
                    });
                    bytes.extend(u32::from(*value).to_le_bytes());
                }
                Command::Scissor {
                    x,
                    y,
                    width,
                    height,
                } => {
                    bytes.push(53);
                    bytes.extend(x.to_le_bytes());
                    bytes.extend(y.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                }
                Command::ColorMask(mask) => {
                    bytes.push(54);
                    for channel in mask {
                        bytes.extend(u32::from(*channel).to_le_bytes());
                    }
                }
                Command::CullFace(value) | Command::FrontFace(value) => {
                    bytes.push(if matches!(command, Command::CullFace(_)) {
                        56
                    } else {
                        57
                    });
                    bytes.extend(value.to_le_bytes());
                }
                Command::GetError => bytes.push(58),
                Command::ReadDrawingBuffer => bytes.push(59),
                Command::GetParameter(pname) => {
                    bytes.push(61);
                    bytes.extend(pname.to_le_bytes());
                }
                Command::GetAttribLocation { program, name }
                | Command::GetUniformLocation { program, name }
                | Command::UniformFloat { program, name, .. }
                | Command::UniformInt { program, name, .. } => {
                    bytes.push(match command {
                        Command::GetAttribLocation { .. } => 62,
                        Command::GetUniformLocation { .. } => 63,
                        Command::UniformInt { .. } => 77,
                        _ => 68,
                    });
                    bytes.extend(program.to_le_bytes());
                    bytes.extend((name.len() as u32).to_le_bytes());
                    bytes.extend(name.as_bytes());
                    match command {
                        Command::UniformFloat {
                            components, value, ..
                        } => {
                            bytes.extend(components.to_le_bytes());
                            bytes.extend((value.len() as u32).to_le_bytes());
                            for v in value {
                                bytes.extend(v.to_le_bytes());
                            }
                        }
                        Command::UniformInt {
                            components, value, ..
                        } => {
                            bytes.extend(components.to_le_bytes());
                            bytes.extend((value.len() as u32).to_le_bytes());
                            for v in value {
                                bytes.extend(v.to_le_bytes());
                            }
                        }
                        _ => {}
                    }
                }
                Command::ProgramParameter { id, pname }
                | Command::ShaderParameter { id, pname } => {
                    bytes.push(if matches!(command, Command::ProgramParameter { .. }) {
                        64
                    } else {
                        65
                    });
                    bytes.extend(id.to_le_bytes());
                    bytes.extend(pname.to_le_bytes());
                }
                Command::ActiveInfo {
                    program,
                    index,
                    uniform,
                } => {
                    bytes.push(66);
                    bytes.extend(program.to_le_bytes());
                    bytes.extend(index.to_le_bytes());
                    bytes.extend(u32::from(*uniform).to_le_bytes());
                }
                Command::ShaderPrecision { shader, precision } => {
                    bytes.push(67);
                    bytes.extend(shader.to_le_bytes());
                    bytes.extend(precision.to_le_bytes());
                }
                Command::ClearColor(color) => {
                    bytes.push(69);
                    for value in color {
                        bytes.extend(value.to_le_bytes());
                    }
                }
                Command::ClearMask(mask) => {
                    bytes.push(70);
                    bytes.extend(mask.to_le_bytes());
                }
                Command::DepthClearValue(value) => {
                    bytes.push(71);
                    bytes.extend(value.to_le_bytes());
                }
                Command::Resize { width, height } => {
                    bytes.push(72);
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                }
                Command::VertexAttribValue { index, value } => {
                    bytes.push(78);
                    bytes.extend(index.to_le_bytes());
                    for component in value {
                        bytes.extend(component.to_le_bytes());
                    }
                }
                Command::CurrentVertexAttrib(index) => {
                    bytes.push(79);
                    bytes.extend(index.to_le_bytes());
                }
                Command::ResetDrawingBuffer => bytes.push(73),
                Command::ReadPixelsRect {
                    x,
                    y,
                    width,
                    height,
                } => {
                    bytes.push(74);
                    bytes.extend(x.to_le_bytes());
                    bytes.extend(y.to_le_bytes());
                    bytes.extend(width.to_le_bytes());
                    bytes.extend(height.to_le_bytes());
                }
            }
            ensure!(
                bytes.len() <= MAX_REQUEST_BYTES,
                "graphics request too large"
            );
        }
        Ok(bytes)
    }
}

pub fn validate_blend_factors(
    src_rgb: u32,
    dst_rgb: u32,
    src_alpha: u32,
    dst_alpha: u32,
) -> Result<()> {
    for (factor, source) in [
        (src_rgb, true),
        (dst_rgb, false),
        (src_alpha, true),
        (dst_alpha, false),
    ] {
        ensure!(
            matches!(factor, 0 | 1 | 0x0300..=0x0307 | 0x8001..=0x8004)
                || (source && factor == 0x0308),
            "invalid blend factor"
        );
    }
    // WebGL forbids mixing constant color and constant alpha in the RGB factors.
    ensure!(
        !((matches!(src_rgb, 0x8001 | 0x8002) && matches!(dst_rgb, 0x8003 | 0x8004))
            || (matches!(dst_rgb, 0x8001 | 0x8002) && matches!(src_rgb, 0x8003 | 0x8004))),
        "incompatible constant blend factors"
    );
    Ok(())
}

pub fn validate_blend_equations(rgb: u32, alpha: u32) -> Result<()> {
    ensure!(
        [rgb, alpha]
            .iter()
            .all(|v| matches!(v, 0x8006 | 0x800a | 0x800b)),
        "invalid blend equation"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stencil_commands_are_fixed_size_and_keep_native_validation() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }.encode().unwrap();
        for (opcode, words) in [(86, vec![0x0b90u32, 1]), (87, vec![u32::MAX]),
            (88, vec![0x0408, 0x0207, u32::MAX, u32::MAX]),
            (89, vec![0x0404, 0x12345678]), (90, vec![0x0405, 0x1e00, 0x1e01, 0x8507])] {
            let mut wire = header[..14].to_vec(); wire.push(opcode);
            for word in words { wire.extend(word.to_le_bytes()); }
            let batch = Batch::decode(&wire).expect("stencil commands must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), 0);
            for length in 0..wire.len() { assert!(Batch::decode(&wire[..length]).is_err()); }
            wire.push(0); assert!(Batch::decode(&wire).is_err());
        }
    }

    #[test]
    fn color_renderbuffer_wire_is_fixed_size_and_preserves_recoverable_errors() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }.encode().unwrap();
        for (opcode, words) in [(84, vec![41u32, 0x8056, 2, 2]),
            (84, vec![0, u32::MAX, 0, 0]), (85, vec![0x8ce0, 41]), (85, vec![0, 0])] {
            let mut wire = header[..14].to_vec();
            wire.push(opcode);
            for word in words { wire.extend(word.to_le_bytes()); }
            let batch = Batch::decode(&wire).expect("color renderbuffer commands must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), 0);
            for length in 0..wire.len() { assert!(Batch::decode(&wire[..length]).is_err()); }
            wire.push(0);
            assert!(Batch::decode(&wire).is_err());
        }
    }

    #[test]
    fn typed_vertex_pointer_wire_is_fixed_size_and_keeps_native_validation() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }
            .encode().unwrap();
        for words in [[1u32, 41, 4, 0x1401, 1, 7, 3], [u32::MAX, 41, 0, 0, 0, u32::MAX, u32::MAX]] {
            let mut wire = header[..14].to_vec();
            wire.push(83);
            for word in words { wire.extend(word.to_le_bytes()); }
            let batch = Batch::decode(&wire).expect("typed vertex pointers must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), 0);
            assert_eq!(batch.commands[0].reply_bytes(4), None);
            for length in 0..wire.len() { assert!(Batch::decode(&wire[..length]).is_err()); }
            wire.push(0);
            assert!(Batch::decode(&wire).is_err());
        }
    }

    #[test]
    fn renderbuffer_query_wire_is_fixed_size_with_recoverable_parameter_validation() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }
            .encode().unwrap();
        for (id, pname) in [(41u32, 0x8d44u32), (0, u32::MAX)] {
            let mut wire = header[..14].to_vec();
            wire.push(82);
            wire.extend(id.to_le_bytes());
            wire.extend(pname.to_le_bytes());
            let batch = Batch::decode(&wire).expect("renderbuffer queries must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), 4);
            assert_eq!(batch.commands[0].reply_bytes(4), Some(4));
            for length in 0..wire.len() {
                assert!(Batch::decode(&wire[..length]).is_err());
            }
            wire.push(0);
            assert!(Batch::decode(&wire).is_err());
        }
    }

    #[test]
    fn buffer_sub_data_wire_bounds_payload_without_rejecting_native_range_errors() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }
            .encode().unwrap();
        for length in [0, 7, MAX_BUFFER_BYTES] {
            let mut wire = header[..14].to_vec();
            wire.push(81);
            for word in [41, 0x8892, u32::MAX, length as u32] {
                wire.extend(word.to_le_bytes());
            }
            wire.extend(vec![0xa5; length]);
            let batch = Batch::decode(&wire).expect("buffer subdata must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), 0);
            assert_eq!(batch.commands[0].reply_bytes(4), None);
            for cut in [0, 14, 18, 22, 26, wire.len() - 1] {
                assert!(Batch::decode(&wire[..cut]).is_err());
            }
            wire.push(0);
            assert!(Batch::decode(&wire).is_err());
        }
        let mut oversized = header[..14].to_vec();
        oversized.push(81);
        for word in [41, 0x8892, 0, MAX_BUFFER_BYTES as u32 + 1] {
            oversized.extend(word.to_le_bytes());
        }
        assert!(Batch::decode(&oversized).is_err());
    }

    #[test]
    fn framebuffer_attachment_query_wire_is_bounded_and_keeps_native_validation() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }
            .encode().unwrap();
        for (attachment, pname) in [(0x8ce0u32, 0x8cd1u32), (u32::MAX, u32::MAX)] {
            let mut wire = header[..14].to_vec();
            wire.push(80);
            wire.extend(attachment.to_le_bytes());
            wire.extend(pname.to_le_bytes());
            let batch = Batch::decode(&wire).expect("framebuffer attachment queries must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), 4);
            assert_eq!(batch.commands[0].reply_bytes(4), Some(4));
            for length in 0..wire.len() {
                assert!(Batch::decode(&wire[..length]).is_err());
            }
            wire.push(0);
            assert!(Batch::decode(&wire).is_err());
        }
    }

    #[test]
    fn constant_attribute_wire_is_fixed_size_and_preserves_float_bits() {
        let header = Batch { width: 1, height: 1, commands: vec![Command::GetError] }
            .encode().unwrap();
        for opcode in [78, 79] {
            let mut wire = header[..14].to_vec();
            wire.push(opcode);
            wire.extend(u32::MAX.to_le_bytes());
            if opcode == 78 {
                for bits in [0x8000_0000u32, 0x7fc0_1234, 0x7f80_0000, 0xff80_0000] {
                    wire.extend(bits.to_le_bytes());
                }
            }
            let batch = Batch::decode(&wire).expect("constant attributes must decode");
            assert_eq!(batch.encode().unwrap(), wire);
            assert_eq!(batch.readback_bytes().unwrap(), if opcode == 79 { 16 } else { 0 });
            assert_eq!(batch.commands[0].reply_bytes(4), if opcode == 79 { Some(16) } else { None });
            for length in 0..wire.len() {
                assert!(Batch::decode(&wire[..length]).is_err());
            }
            wire.push(0);
            assert!(Batch::decode(&wire).is_err());
        }
    }

    #[test]
    fn integer_uniform_wire_preserves_signed_values_and_rejects_malformed_shapes() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![Command::UniformInt {
                program: 1,
                name: "values[0]".into(),
                components: 2,
                value: vec![i32::MIN, -1, 0, i32::MAX],
            }],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(wire[14], 77);
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        assert_eq!(batch.readback_bytes().unwrap(), 0);
        assert_eq!(
            &wire[wire.len() - 16..],
            &[
                0, 0, 0, 128, 255, 255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 127
            ]
        );
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for (components, count) in [(0, 1), (5, 5), (2, 3), (1, 0), (4, 4100)] {
            let invalid = Batch {
                width: 1,
                height: 1,
                commands: vec![Command::UniformInt {
                    program: 1,
                    name: "values".into(),
                    components,
                    value: vec![0; count],
                }],
            };
            assert!(invalid.encode().is_err());
        }
        let mut oversized = wire;
        let count_offset = 14 + 1 + 4 + 4 + "values[0]".len() + 4;
        oversized[count_offset..count_offset + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Batch::decode(&oversized).is_err());
    }

    #[test]
    fn mipmap_and_null_allocation_keep_uploads_bounded() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![
                Command::TextureAllocate2D {
                    unit: 3,
                    width: 256,
                    height: 256,
                },
                Command::GenerateMipmap(3),
                Command::TextureAllocate2D {
                    unit: 3,
                    width: 0,
                    height: 0,
                },
            ],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        assert_eq!(batch.readback_bytes().unwrap(), 0);
        assert!(texture_upload_bytes(256, 256).is_err());
        assert!(texture_storage_bytes(4097, 1).is_err());
        assert_eq!(texture_storage_bytes(256, 256).unwrap(), 256 * 256 * 4);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
    }

    #[test]
    fn decodes_scissor_enable() {
        let wire = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x34\x01\0\0\0";
        let batch = Batch::decode(wire).expect("scissor enable command");
        assert_eq!(batch.encode().unwrap(), wire);
    }

    #[test]
    fn raster_wire_validates_extents_boolean_masks_and_face_enums() {
        let batch = Batch {
            width: 2,
            height: 2,
            commands: vec![
                Command::ScissorTest(true),
                Command::Scissor {
                    x: -1,
                    y: -2,
                    width: 3,
                    height: 0,
                },
                Command::ColorMask([true, false, true, false]),
                Command::Cull(true),
                Command::CullFace(0x0408),
                Command::FrontFace(0x0900),
            ],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        assert_eq!(batch.readback_bytes().unwrap(), 0);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for (offset, value) in [
            (15, 2u32),
            (28, u32::MAX),
            (32, u32::MAX),
            (37, 2),
            (41, 2),
            (45, 2),
            (49, 2),
            (54, 2),
            (59, 0),
            (64, 0),
        ] {
            let mut invalid = wire.clone();
            invalid[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            assert!(Batch::decode(&invalid).is_err(), "offset {offset}");
        }
    }

    #[test]
    fn decodes_blend_enable() {
        let wire = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x30\x01\0\0\0";
        let batch = Batch::decode(wire).expect("blend enable command");
        assert_eq!(batch.encode().unwrap(), wire);
    }

    #[test]
    fn blend_wire_rejects_invalid_factors_equations_and_truncation() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![
                Command::Blend(true),
                Command::BlendFuncSeparate {
                    src_rgb: 0x0302,
                    dst_rgb: 0x0303,
                    src_alpha: 1,
                    dst_alpha: 0,
                },
                Command::BlendEquationSeparate {
                    rgb: 0x800a,
                    alpha: 0x800b,
                },
                Command::BlendColor([0.25, 0.5, 2., -1.]),
                Command::Blend(false),
            ],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        assert_eq!(batch.readback_bytes().unwrap(), 0);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for (offset, word) in [
            (15, 2u32),
            (20, 0xffff),
            (24, 0x0308),
            (28, 0xffff),
            (32, 0x0308),
            (37, 0x8007),
            (41, 0x8008),
            (46, f32::NAN.to_bits()),
            (50, f32::INFINITY.to_bits()),
            (63, 2),
        ] {
            let mut invalid = wire.clone();
            invalid[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
            assert!(Batch::decode(&invalid).is_err(), "offset {offset}");
        }
        for factors in [
            [0x8001, 0x8003, 1, 0],
            [0x8002, 0x8004, 1, 0],
            [0x8003, 0x8002, 1, 0],
            [0x8004, 0x8001, 1, 0],
        ] {
            let mut invalid = wire.clone();
            for (offset, value) in [20, 24, 28, 32].into_iter().zip(factors) {
                invalid[offset..offset + 4].copy_from_slice(&u32::to_le_bytes(value));
            }
            assert!(Batch::decode(&invalid).is_err());
        }
    }
    #[test]
    fn decodes_depth_test_enable() {
        let wire = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x2c\x01\0\0\0";
        let batch = Batch::decode(wire).expect("depth test command");
        assert_eq!(batch.encode().unwrap(), wire);
    }
    #[test]
    fn depth_wire_rejects_invalid_bools_enums_and_storage_sizes() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![
                Command::CreateDepthBuffer(1),
                Command::DepthBufferStorage {
                    id: 1,
                    width: 2,
                    height: 2,
                },
                Command::FramebufferDepthBuffer(1),
                Command::DepthFunc(0x0201),
                Command::DepthTest(true),
                Command::DepthMask(false),
                Command::ClearDepth(1.),
                Command::FramebufferDepthBuffer(0),
                Command::DeleteDepthBuffer(1),
            ],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for opcode in [44, 46] {
            let mut bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0".to_vec();
            bytes.push(opcode);
            bytes.extend(2u32.to_le_bytes());
            assert!(Batch::decode(&bytes).is_err());
        }
        for command in [
            Command::CreateDepthBuffer(0),
            Command::DeleteDepthBuffer(0),
            Command::DepthBufferStorage {
                id: 0,
                width: 1,
                height: 1,
            },
            Command::DepthBufferStorage {
                id: 1,
                width: u32::MAX,
                height: 1,
            },
            Command::DepthBufferStorage {
                id: 1,
                width: 4096,
                height: 4096,
            },
            Command::DepthFunc(0x0208),
            Command::ClearDepth(f32::NAN),
            Command::ClearDepth(f32::INFINITY),
        ] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![command]
                }
                .encode()
                .is_err()
            );
        }
        assert_eq!(depth_storage_bytes(1024, 2048).unwrap(), 8 * 1024 * 1024);
        assert_eq!(depth_storage_bytes(0, 4096).unwrap(), 0);
        assert!(depth_storage_bytes(1024, 2049).is_err());
    }
    #[test]
    fn decodes_default_framebuffer_binding() {
        let wire = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x24\0\0\0\0";
        let batch = Batch::decode(wire).expect("framebuffer binding command");
        assert_eq!(batch.encode().unwrap(), wire);
    }
    #[test]
    fn framebuffer_wire_preserves_status_reply_and_rejects_invalid_handles() {
        let wire = b"OGL1\x01\0\0\0\x01\0\0\0\x05\0\x23\x01\0\0\0\x24\x01\0\0\0\x25\0\0\0\0\x26\x27\x01\0\0\0";
        let batch = Batch::decode(wire).unwrap();
        assert_eq!(
            batch.commands,
            vec![
                Command::CreateFramebuffer(1),
                Command::BindFramebuffer(1),
                Command::FramebufferTexture2D(0),
                Command::FramebufferStatus,
                Command::DeleteFramebuffer(1)
            ]
        );
        assert_eq!(batch.encode().unwrap(), wire);
        assert_eq!(batch.readback_bytes().unwrap(), 4);
        assert_eq!(Command::FramebufferStatus.reply_bytes(4), Some(4));
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for command in [Command::CreateFramebuffer(0), Command::DeleteFramebuffer(0)] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![command]
                }
                .encode()
                .is_err()
            );
        }
    }
    #[test]
    fn decodes_signed_viewport_origin() {
        let wire = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x21\xff\xff\xff\xff\xfe\xff\xff\xff\x03\0\0\0\x04\0\0\0";
        let batch = Batch::decode(wire).expect("viewport command");
        assert_eq!(batch.encode().unwrap(), wire);
    }
    #[test]
    fn matrix_wire_checks_shape_transpose_and_allocation_boundaries() {
        let matrix = Command::UniformMatrix {
            program: 1,
            name: "m".into(),
            dimension: 2,
            transpose: false,
            value: vec![1., 2., 3., 4.],
        };
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![matrix],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        assert_eq!(&wire[24..36], &[2, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0]);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for (field, value) in [
            (15, 0u32),
            (24, 0),
            (24, 5),
            (28, 1),
            (28, 2),
            (32, 0),
            (32, 3),
            (32, u32::MAX),
        ] {
            let mut invalid = wire.clone();
            invalid[field..field + 4].copy_from_slice(&value.to_le_bytes());
            assert!(Batch::decode(&invalid).is_err());
        }
        for (dimension, length, valid) in [
            (2, 8, true),
            (3, 18, true),
            (4, 32, true),
            (4, MAX_MATRIX_COMPONENTS, true),
            (4, MAX_MATRIX_COMPONENTS + 16, false),
        ] {
            let result = Batch {
                width: 1,
                height: 1,
                commands: vec![Command::UniformMatrix {
                    program: 1,
                    name: "m".into(),
                    dimension,
                    transpose: false,
                    value: vec![1.; length],
                }],
            }
            .encode();
            assert_eq!(result.is_ok(), valid);
            if let Ok(encoded) = result {
                assert!(Batch::decode(&encoded).is_ok());
            }
        }
        for command in [
            Command::UniformMatrix {
                program: 1,
                name: "m".into(),
                dimension: 4,
                transpose: true,
                value: vec![0.; 16],
            },
            Command::UniformMatrix {
                program: 1,
                name: "m\0x".into(),
                dimension: 4,
                transpose: false,
                value: vec![0.; 16],
            },
            Command::Viewport {
                x: 0,
                y: 0,
                width: u32::MAX,
                height: 1,
            },
            Command::Viewport {
                x: 0,
                y: 0,
                width: 1,
                height: u32::MAX,
            },
        ] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![command]
                }
                .encode()
                .is_err()
            );
        }
    }
    #[test]
    fn decodes_index_buffer_upload() {
        let bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x1f\x01\0\0\0\x03\0\0\0\0\x01\x02";
        let batch = Batch::decode(bytes).expect("index upload command");
        assert_eq!(batch.encode().unwrap(), bytes);
    }
    #[test]
    fn indexed_draw_wire_rejects_invalid_types_alignment_and_lengths() {
        let bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x20\x02\0\0\0\x04\0\0\0\x06\0\0\0\x03\x14\0\0\x02\0\0\0";
        let batch = Batch::decode(bytes).unwrap();
        assert_eq!(
            batch.commands,
            vec![Command::DrawElements {
                buffer: 2,
                mode: 4,
                count: 6,
                kind: 0x1403,
                offset: 2
            }]
        );
        assert_eq!(batch.encode().unwrap(), bytes);
        for length in 0..bytes.len() {
            assert!(Batch::decode(&bytes[..length]).is_err());
        }
        for (field, word) in [(15, 0u32), (19, 7), (23, u32::MAX), (27, 0x1405), (31, 1)] {
            let mut invalid = bytes.to_vec();
            invalid[field..field + 4].copy_from_slice(&word.to_le_bytes());
            assert!(Batch::decode(&invalid).is_err());
        }
        let upload = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x1f\x01\0\0\0\x03\0\0\0\0\x01\x02";
        for length in 0..upload.len() {
            assert!(Batch::decode(&upload[..length]).is_err());
        }
        let mut invalid = upload.to_vec();
        invalid[19..23].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Batch::decode(&invalid).is_err());
        for length in [MAX_BUFFER_BYTES, MAX_BUFFER_BYTES + 1] {
            let result = Batch {
                width: 1,
                height: 1,
                commands: vec![Command::IndexBufferData {
                    id: 1,
                    data: vec![0; length],
                }],
            }
            .encode();
            assert_eq!(result.is_ok(), length == MAX_BUFFER_BYTES);
        }
    }
    #[test]
    fn texture_patch_wire_preserves_signed_offsets_and_bounds_payloads() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![Command::TextureSubImage2D {
                unit: 3,
                x: -1,
                y: i32::MAX,
                width: 1,
                height: 1,
                data: vec![1, 2, 3, 4],
            }],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        let mut bad_wire = wire;
        bad_wire[35..39].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Batch::decode(&bad_wire).is_err());
        for (width, height, data) in [
            (1, 1, vec![0; 3]),
            (1, 1, vec![0; 5]),
            (u32::MAX, 0, vec![]),
            (256, 256, vec![0; 256 * 256 * 4]),
        ] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![Command::TextureSubImage2D {
                        unit: 0,
                        x: 0,
                        y: 0,
                        width,
                        height,
                        data,
                    }]
                }
                .encode()
                .is_err()
            );
        }
    }

    #[test]
    fn webgl_query_commands_round_trip_and_bound_payloads() {
        let batch = Batch {
            width: 2,
            height: 3,
            commands: vec![
                Command::GetParameter(0x0d33),
                Command::GetAttribLocation {
                    program: 1,
                    name: "pos".into(),
                },
                Command::GetUniformLocation {
                    program: 1,
                    name: "tint".into(),
                },
                Command::ProgramParameter {
                    id: 1,
                    pname: 0x8b86,
                },
                Command::ShaderParameter {
                    id: 1,
                    pname: 0x8b81,
                },
                Command::ActiveInfo {
                    program: 1,
                    index: 2,
                    uniform: true,
                },
                Command::ShaderPrecision {
                    shader: 0x8b30,
                    precision: 0x8df2,
                },
                Command::UniformFloat {
                    program: 1,
                    name: "tint".into(),
                    components: 3,
                    value: vec![0., 1., 0.],
                },
                Command::ClearColor([0., 0.5, 1., 0.]),
                Command::ClearMask(0x4000),
                Command::DepthClearValue(0.5),
                Command::ResetDrawingBuffer,
                Command::ReadPixelsRect {
                    x: -1,
                    y: 2,
                    width: 3,
                    height: 4,
                },
            ],
        };
        let bytes = batch.encode().unwrap();
        assert_eq!(Batch::decode(&bytes).unwrap(), batch);
        for length in 0..bytes.len() {
            assert!(Batch::decode(&bytes[..length]).is_err());
        }
        for command in [
            Command::UniformFloat {
                program: 1,
                name: "x".into(),
                components: 0,
                value: vec![0.],
            },
            Command::GetUniformLocation {
                program: 1,
                name: "x".repeat(257),
            },
            Command::ReadPixelsRect {
                x: 0,
                y: 0,
                width: u32::MAX,
                height: 0,
            },
        ] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![command]
                }
                .encode()
                .is_err()
            );
        }
    }

    #[test]
    fn decodes_texture_creation_command() {
        let bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x18\x01\0\0\0";
        let batch = Batch::decode(bytes).expect("texture creation command");
        assert_eq!(batch.encode().unwrap(), bytes);
    }
    #[test]
    fn texture_and_uniform_payloads_validate_sizes_and_names() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![
                Command::CreateTexture(1),
                Command::BindTexture2D { unit: 2, id: 1 },
                Command::TextureImage2D {
                    unit: 2,
                    width: 1,
                    height: 1,
                    data: vec![0, 255, 0, 128],
                },
                Command::TextureParameter {
                    unit: 2,
                    pname: 0x2801,
                    value: 0x2600,
                },
                Command::Uniform1i {
                    program: 1,
                    name: "tex".into(),
                    value: -1,
                },
                Command::Uniform4f {
                    program: 1,
                    name: "tint".into(),
                    value: [0., 1., 0.5, -1.],
                },
                Command::DeleteTexture(1),
            ],
        };
        let wire = batch.encode().unwrap();
        assert_eq!(Batch::decode(&wire).unwrap(), batch);
        for length in 0..wire.len() {
            assert!(Batch::decode(&wire[..length]).is_err());
        }
        for command in [
            Command::CreateTexture(0),
            Command::DeleteTexture(0),
            Command::TextureImage2D {
                unit: 0,
                width: 1,
                height: 1,
                data: vec![0; 3],
            },
            Command::TextureImage2D {
                unit: 0,
                width: 1,
                height: 1,
                data: vec![0; 5],
            },
            Command::TextureImage2D {
                unit: 0,
                width: u32::MAX,
                height: u32::MAX,
                data: vec![],
            },
            Command::TextureImage2D {
                unit: 0,
                width: 256,
                height: 256,
                data: vec![0; 256 * 256 * 4],
            },
            Command::TextureParameter {
                unit: 0,
                pname: 0,
                value: 0,
            },
            Command::Uniform1i {
                program: 0,
                name: "tex".into(),
                value: 1,
            },
            Command::Uniform1i {
                program: 1,
                name: "a".repeat(257),
                value: 1,
            },
            Command::Uniform4f {
                program: 1,
                name: "a\0b".into(),
                value: [0.; 4],
            },
            Command::Uniform4f {
                program: 1,
                name: "é".into(),
                value: [0.; 4],
            },
        ] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![command]
                }
                .encode()
                .is_err()
            );
        }
        let upload = Batch {
            width: 1,
            height: 1,
            commands: vec![Command::TextureImage2D {
                unit: 0,
                width: 1,
                height: 1,
                data: vec![0; 4],
            }],
        }
        .encode()
        .unwrap();
        for field in [19, 23, 27] {
            let mut invalid = upload.clone();
            invalid[field..field + 4].copy_from_slice(&u32::MAX.to_le_bytes());
            assert!(Batch::decode(&invalid).is_err());
        }
        let mut name = Batch {
            width: 1,
            height: 1,
            commands: vec![Command::Uniform1i {
                program: 1,
                name: "tex".into(),
                value: 1,
            }],
        }
        .encode()
        .unwrap();
        name[19..23].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Batch::decode(&name).is_err());
    }
    #[test]
    fn decodes_program_unbind_command() {
        let bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x10\0\0\0\0";
        let batch = Batch::decode(bytes).expect("program binding command");
        assert_eq!(batch.encode().unwrap(), bytes);
    }
    #[test]
    fn vertex_commands_reject_malformed_payloads_before_native_calls() {
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![
                Command::CreateBuffer(1),
                Command::BufferData {
                    id: 1,
                    data: vec![0, 255, 0, 128],
                },
                Command::BindAttribLocation {
                    program: 1,
                    index: 2,
                    name: "pos".into(),
                },
                Command::VertexAttribPointer {
                    index: 2,
                    buffer: 1,
                    size: 1,
                    stride: 4,
                    offset: 0,
                },
                Command::EnableVertexAttrib {
                    index: 2,
                    enabled: true,
                },
                Command::DrawArrays {
                    mode: 0,
                    first: 0,
                    count: 1,
                },
                Command::EnableVertexAttrib {
                    index: 2,
                    enabled: false,
                },
                Command::DeleteBuffer(1),
            ],
        };
        let bytes = batch.encode().unwrap();
        assert_eq!(Batch::decode(&bytes).unwrap(), batch);
        for length in 0..bytes.len() {
            assert!(Batch::decode(&bytes[..length]).is_err());
        }
        for mut wire in [
            b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x13\x01\0\0\0\xff\xff\xff\xff".to_vec(),
            b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x11\x01\0\0\0\0\0\0\0\xff\xff\xff\xff".to_vec(),
            b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x16\0\0\0\0\x02\0\0\0".to_vec(),
        ] {
            assert!(Batch::decode(&wire).is_err());
            wire.extend([0; 16]);
            assert!(Batch::decode(&wire).is_err());
        }
        for command in [
            Command::BufferData {
                id: 0,
                data: vec![],
            },
            Command::BufferData {
                id: 1,
                data: vec![0; MAX_BUFFER_BYTES + 1],
            },
            Command::BindAttribLocation {
                program: 1,
                index: 0,
                name: "a\0b".into(),
            },
            Command::BindAttribLocation {
                program: 1,
                index: 0,
                name: "a".repeat(257),
            },
            Command::VertexAttribPointer {
                index: 0,
                buffer: 1,
                size: 0,
                stride: 0,
                offset: 0,
            },
            Command::VertexAttribPointer {
                index: 0,
                buffer: 1,
                size: 5,
                stride: 0,
                offset: 0,
            },
            Command::VertexAttribPointer {
                index: 0,
                buffer: 1,
                size: 2,
                stride: 256,
                offset: 0,
            },
            Command::VertexAttribPointer {
                index: 0,
                buffer: 1,
                size: 2,
                stride: 3,
                offset: 0,
            },
            Command::VertexAttribPointer {
                index: 0,
                buffer: 1,
                size: 2,
                stride: 0,
                offset: 3,
            },
            Command::DrawArrays {
                mode: 7,
                first: 0,
                count: 1,
            },
            Command::DrawArrays {
                mode: 4,
                first: u32::MAX,
                count: 1,
            },
            Command::DrawArrays {
                mode: 4,
                first: 0,
                count: u32::MAX,
            },
        ] {
            assert!(
                Batch {
                    width: 1,
                    height: 1,
                    commands: vec![command]
                }
                .encode()
                .is_err()
            );
        }
        assert!(
            Batch {
                width: 1,
                height: 1,
                commands: vec![
                    Command::BufferData {
                        id: 1,
                        data: vec![0; MAX_BUFFER_BYTES]
                    },
                    Command::BufferData {
                        id: 2,
                        data: vec![0; MAX_BUFFER_BYTES]
                    },
                ]
            }
            .encode()
            .is_err()
        );
    }
    #[test]
    fn program_commands_validate_handles_lengths_and_reply_budget() {
        let bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x07\0\x09\x01\0\0\0\x0a\x01\0\0\0\x02\0\0\0\x0b\x01\0\0\0\x02\0\0\0\x0c\x01\0\0\0\x0d\x01\0\0\0\x0e\x01\0\0\0\x0f\x01\0\0\0";
        let mut batch = Batch::decode(bytes).unwrap();
        assert_eq!(
            batch.commands,
            vec![
                Command::CreateProgram(1),
                Command::AttachShader {
                    program: 1,
                    shader: 2
                },
                Command::DetachShader {
                    program: 1,
                    shader: 2
                },
                Command::LinkProgram(1),
                Command::ProgramStatus(1),
                Command::ProgramInfoLog(1),
                Command::DeleteProgram(1),
            ]
        );
        assert_eq!(batch.encode().unwrap(), bytes);
        assert_eq!(batch.readback_bytes().unwrap(), 4108);
        for length in 0..bytes.len() {
            assert!(Batch::decode(&bytes[..length]).is_err());
        }
        for command in [
            Command::CreateProgram(0),
            Command::LinkProgram(0),
            Command::ProgramStatus(0),
            Command::ProgramInfoLog(0),
            Command::DeleteProgram(0),
            Command::AttachShader {
                program: 0,
                shader: 1,
            },
            Command::AttachShader {
                program: 1,
                shader: 0,
            },
            Command::DetachShader {
                program: 0,
                shader: 1,
            },
            Command::DetachShader {
                program: 1,
                shader: 0,
            },
        ] {
            batch.commands = vec![command];
            assert!(batch.encode().is_err());
        }
    }
    #[test]
    fn shader_source_framing_is_bounded_and_binary_safe() {
        let bytes = b"OGL1\x01\0\0\0\x01\0\0\0\x01\0\x04\x01\0\0\0\x03\0\0\0a\0b";
        let batch = Batch::decode(bytes).unwrap();
        assert_eq!(
            batch.commands,
            vec![Command::ShaderSource {
                id: 1,
                source: "a\0b".into()
            }]
        );
        assert_eq!(batch.encode().unwrap(), bytes);
        for length in 0..bytes.len() {
            assert!(Batch::decode(&bytes[..length]).is_err());
        }
        let mut oversized = bytes.to_vec();
        oversized[19..23].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Batch::decode(&oversized).is_err());
        let batch = Batch {
            width: 1,
            height: 1,
            commands: vec![Command::ShaderSource {
                id: 1,
                source: "x".repeat(MAX_SHADER_SOURCE_BYTES + 1),
            }],
        };
        assert!(batch.encode().is_err());
    }
    #[test]
    fn decodes_versioned_commands_and_rejects_truncation() {
        let bytes =
            b"OGL1\x03\0\0\0\x02\0\0\0\x02\0\x01\0\0\x80\x3f\0\0\0\0\0\0\0\0\0\0\x80\x3f\x02";
        let expected = Batch {
            width: 3,
            height: 2,
            commands: vec![Command::Clear([1., 0., 0., 1.]), Command::ReadPixels],
        };
        assert_eq!(Batch::decode(bytes).unwrap(), expected);
        assert_eq!(expected.encode().unwrap(), bytes);
        for length in 0..bytes.len() {
            assert!(Batch::decode(&bytes[..length]).is_err(), "length {length}");
        }
        let mut unknown = bytes.to_vec();
        unknown[14] = 255;
        assert!(Batch::decode(&unknown).is_err());
        let mut bad_version = bytes.to_vec();
        bad_version[3] = b'2';
        assert!(Batch::decode(&bad_version).is_err());
    }
    #[test]
    fn rejects_excessive_dimensions_commands_and_readback() {
        for batch in [
            Batch {
                width: 0,
                height: 1,
                commands: vec![],
            },
            Batch {
                width: u32::MAX,
                height: u32::MAX,
                commands: vec![],
            },
            Batch {
                width: 1,
                height: 1,
                commands: (0..65).map(|_| Command::ReadPixels).collect(),
            },
            Batch {
                width: 4096,
                height: 4096,
                commands: vec![Command::ReadPixels, Command::ReadPixels],
            },
        ] {
            assert!(batch.encode().is_err());
        }
    }
}
