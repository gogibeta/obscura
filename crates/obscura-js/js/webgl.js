// Compiled only into the experimental native-webgl build. Graphics start on first getContext.
let __obscuraInitializeWebGL;
const __obscuraCreateWebGL = (() => {
  const ops = __obscuraCore.ops;
  const contexts = new WeakMap();
  const objects = new WeakMap();
  const getContextRecord = WeakMap.prototype.get.bind(contexts);
  const setContextRecord = WeakMap.prototype.set.bind(contexts);
  const getObjectRecord = WeakMap.prototype.get.bind(objects);
  const setObjectRecord = WeakMap.prototype.set.bind(objects);
  const assignRecord = Object.assign;
  const recordPrototype = Object.create(null);
  const ownerArray = Array.from.bind(Array);
  const OwnerFloat32Array = Float32Array;
  const OwnerInt32Array = Int32Array;
  const OwnerUint32Array = Uint32Array;
  const createObject = Object.create;
  const scheduleMicrotask = queueMicrotask;
  const isArrayBufferView = ArrayBuffer.isView;
  const token = {};
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const BufferBytes = Uint8Array;
  const BufferView = DataView;
  const typedArrayPrototype = Object.getPrototypeOf(BufferBytes.prototype);
  const typedArrayKind = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArrayPrototype, Symbol.toStringTag).get);
  const byteLength = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArrayPrototype, 'byteLength').get);
  const byteOffset = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArrayPrototype, 'byteOffset').get);
  const byteBuffer = Function.prototype.call.bind(Object.getOwnPropertyDescriptor(typedArrayPrototype, 'buffer').get);
  const setBytes = Function.prototype.call.bind(BufferBytes.prototype.set);
  const writeUint16 = Function.prototype.call.bind(BufferView.prototype.setUint16);
  const writeUint32 = Function.prototype.call.bind(BufferView.prototype.setUint32);
  const writeFloat32 = Function.prototype.call.bind(BufferView.prototype.setFloat32);
  const readUint32 = Function.prototype.call.bind(BufferView.prototype.getUint32);
  const bufferResizable = Object.getOwnPropertyDescriptor(ArrayBuffer.prototype, 'resizable')?.get;
  const constants = {
  "DEPTH_BUFFER_BIT": 256,
  "STENCIL_BUFFER_BIT": 1024,
  "COLOR_BUFFER_BIT": 16384,
  "POINTS": 0,
  "LINES": 1,
  "LINE_LOOP": 2,
  "LINE_STRIP": 3,
  "TRIANGLES": 4,
  "TRIANGLE_STRIP": 5,
  "TRIANGLE_FAN": 6,
  "ZERO": 0,
  "ONE": 1,
  "SRC_COLOR": 768,
  "ONE_MINUS_SRC_COLOR": 769,
  "SRC_ALPHA": 770,
  "ONE_MINUS_SRC_ALPHA": 771,
  "DST_ALPHA": 772,
  "ONE_MINUS_DST_ALPHA": 773,
  "DST_COLOR": 774,
  "ONE_MINUS_DST_COLOR": 775,
  "SRC_ALPHA_SATURATE": 776,
  "FUNC_ADD": 32774,
  "BLEND_EQUATION": 32777,
  "BLEND_EQUATION_RGB": 32777,
  "BLEND_EQUATION_ALPHA": 34877,
  "FUNC_SUBTRACT": 32778,
  "FUNC_REVERSE_SUBTRACT": 32779,
  "BLEND_DST_RGB": 32968,
  "BLEND_SRC_RGB": 32969,
  "BLEND_DST_ALPHA": 32970,
  "BLEND_SRC_ALPHA": 32971,
  "CONSTANT_COLOR": 32769,
  "ONE_MINUS_CONSTANT_COLOR": 32770,
  "CONSTANT_ALPHA": 32771,
  "ONE_MINUS_CONSTANT_ALPHA": 32772,
  "BLEND_COLOR": 32773,
  "ARRAY_BUFFER": 34962,
  "ELEMENT_ARRAY_BUFFER": 34963,
  "ARRAY_BUFFER_BINDING": 34964,
  "ELEMENT_ARRAY_BUFFER_BINDING": 34965,
  "STREAM_DRAW": 35040,
  "STATIC_DRAW": 35044,
  "DYNAMIC_DRAW": 35048,
  "BUFFER_SIZE": 34660,
  "BUFFER_USAGE": 34661,
  "CURRENT_VERTEX_ATTRIB": 34342,
  "FRONT": 1028,
  "BACK": 1029,
  "FRONT_AND_BACK": 1032,
  "TEXTURE_2D": 3553,
  "CULL_FACE": 2884,
  "BLEND": 3042,
  "DITHER": 3024,
  "STENCIL_TEST": 2960,
  "DEPTH_TEST": 2929,
  "SCISSOR_TEST": 3089,
  "POLYGON_OFFSET_FILL": 32823,
  "SAMPLE_ALPHA_TO_COVERAGE": 32926,
  "SAMPLE_COVERAGE": 32928,
  "NO_ERROR": 0,
  "INVALID_ENUM": 1280,
  "INVALID_VALUE": 1281,
  "INVALID_OPERATION": 1282,
  "OUT_OF_MEMORY": 1285,
  "CW": 2304,
  "CCW": 2305,
  "LINE_WIDTH": 2849,
  "ALIASED_POINT_SIZE_RANGE": 33901,
  "ALIASED_LINE_WIDTH_RANGE": 33902,
  "CULL_FACE_MODE": 2885,
  "FRONT_FACE": 2886,
  "DEPTH_RANGE": 2928,
  "DEPTH_WRITEMASK": 2930,
  "DEPTH_CLEAR_VALUE": 2931,
  "DEPTH_FUNC": 2932,
  "STENCIL_CLEAR_VALUE": 2961,
  "STENCIL_FUNC": 2962,
  "STENCIL_FAIL": 2964,
  "STENCIL_PASS_DEPTH_FAIL": 2965,
  "STENCIL_PASS_DEPTH_PASS": 2966,
  "STENCIL_REF": 2967,
  "STENCIL_VALUE_MASK": 2963,
  "STENCIL_WRITEMASK": 2968,
  "STENCIL_BACK_FUNC": 34816,
  "STENCIL_BACK_FAIL": 34817,
  "STENCIL_BACK_PASS_DEPTH_FAIL": 34818,
  "STENCIL_BACK_PASS_DEPTH_PASS": 34819,
  "STENCIL_BACK_REF": 36003,
  "STENCIL_BACK_VALUE_MASK": 36004,
  "STENCIL_BACK_WRITEMASK": 36005,
  "VIEWPORT": 2978,
  "SCISSOR_BOX": 3088,
  "COLOR_CLEAR_VALUE": 3106,
  "COLOR_WRITEMASK": 3107,
  "UNPACK_ALIGNMENT": 3317,
  "PACK_ALIGNMENT": 3333,
  "MAX_TEXTURE_SIZE": 3379,
  "MAX_VIEWPORT_DIMS": 3386,
  "SUBPIXEL_BITS": 3408,
  "RED_BITS": 3410,
  "GREEN_BITS": 3411,
  "BLUE_BITS": 3412,
  "ALPHA_BITS": 3413,
  "DEPTH_BITS": 3414,
  "STENCIL_BITS": 3415,
  "POLYGON_OFFSET_UNITS": 10752,
  "POLYGON_OFFSET_FACTOR": 32824,
  "TEXTURE_BINDING_2D": 32873,
  "SAMPLE_BUFFERS": 32936,
  "SAMPLES": 32937,
  "SAMPLE_COVERAGE_VALUE": 32938,
  "SAMPLE_COVERAGE_INVERT": 32939,
  "COMPRESSED_TEXTURE_FORMATS": 34467,
  "DONT_CARE": 4352,
  "FASTEST": 4353,
  "NICEST": 4354,
  "GENERATE_MIPMAP_HINT": 33170,
  "BYTE": 5120,
  "UNSIGNED_BYTE": 5121,
  "SHORT": 5122,
  "UNSIGNED_SHORT": 5123,
  "INT": 5124,
  "UNSIGNED_INT": 5125,
  "FLOAT": 5126,
  "DEPTH_COMPONENT": 6402,
  "ALPHA": 6406,
  "RGB": 6407,
  "RGBA": 6408,
  "LUMINANCE": 6409,
  "LUMINANCE_ALPHA": 6410,
  "UNSIGNED_SHORT_4_4_4_4": 32819,
  "UNSIGNED_SHORT_5_5_5_1": 32820,
  "UNSIGNED_SHORT_5_6_5": 33635,
  "FRAGMENT_SHADER": 35632,
  "VERTEX_SHADER": 35633,
  "MAX_VERTEX_ATTRIBS": 34921,
  "MAX_VERTEX_UNIFORM_VECTORS": 36347,
  "MAX_VARYING_VECTORS": 36348,
  "MAX_COMBINED_TEXTURE_IMAGE_UNITS": 35661,
  "MAX_VERTEX_TEXTURE_IMAGE_UNITS": 35660,
  "MAX_TEXTURE_IMAGE_UNITS": 34930,
  "MAX_FRAGMENT_UNIFORM_VECTORS": 36349,
  "SHADER_TYPE": 35663,
  "DELETE_STATUS": 35712,
  "LINK_STATUS": 35714,
  "VALIDATE_STATUS": 35715,
  "ATTACHED_SHADERS": 35717,
  "ACTIVE_UNIFORMS": 35718,
  "ACTIVE_ATTRIBUTES": 35721,
  "SHADING_LANGUAGE_VERSION": 35724,
  "CURRENT_PROGRAM": 35725,
  "NEVER": 512,
  "LESS": 513,
  "EQUAL": 514,
  "LEQUAL": 515,
  "GREATER": 516,
  "NOTEQUAL": 517,
  "GEQUAL": 518,
  "ALWAYS": 519,
  "KEEP": 7680,
  "REPLACE": 7681,
  "INCR": 7682,
  "DECR": 7683,
  "INVERT": 5386,
  "INCR_WRAP": 34055,
  "DECR_WRAP": 34056,
  "VENDOR": 7936,
  "RENDERER": 7937,
  "VERSION": 7938,
  "NEAREST": 9728,
  "LINEAR": 9729,
  "NEAREST_MIPMAP_NEAREST": 9984,
  "LINEAR_MIPMAP_NEAREST": 9985,
  "NEAREST_MIPMAP_LINEAR": 9986,
  "LINEAR_MIPMAP_LINEAR": 9987,
  "TEXTURE_MAG_FILTER": 10240,
  "TEXTURE_MIN_FILTER": 10241,
  "TEXTURE_WRAP_S": 10242,
  "TEXTURE_WRAP_T": 10243,
  "TEXTURE": 5890,
  "TEXTURE_CUBE_MAP": 34067,
  "TEXTURE_BINDING_CUBE_MAP": 34068,
  "TEXTURE_CUBE_MAP_POSITIVE_X": 34069,
  "TEXTURE_CUBE_MAP_NEGATIVE_X": 34070,
  "TEXTURE_CUBE_MAP_POSITIVE_Y": 34071,
  "TEXTURE_CUBE_MAP_NEGATIVE_Y": 34072,
  "TEXTURE_CUBE_MAP_POSITIVE_Z": 34073,
  "TEXTURE_CUBE_MAP_NEGATIVE_Z": 34074,
  "MAX_CUBE_MAP_TEXTURE_SIZE": 34076,
  "TEXTURE0": 33984,
  "TEXTURE1": 33985,
  "TEXTURE2": 33986,
  "TEXTURE3": 33987,
  "TEXTURE4": 33988,
  "TEXTURE5": 33989,
  "TEXTURE6": 33990,
  "TEXTURE7": 33991,
  "TEXTURE8": 33992,
  "TEXTURE9": 33993,
  "TEXTURE10": 33994,
  "TEXTURE11": 33995,
  "TEXTURE12": 33996,
  "TEXTURE13": 33997,
  "TEXTURE14": 33998,
  "TEXTURE15": 33999,
  "TEXTURE16": 34000,
  "TEXTURE17": 34001,
  "TEXTURE18": 34002,
  "TEXTURE19": 34003,
  "TEXTURE20": 34004,
  "TEXTURE21": 34005,
  "TEXTURE22": 34006,
  "TEXTURE23": 34007,
  "TEXTURE24": 34008,
  "TEXTURE25": 34009,
  "TEXTURE26": 34010,
  "TEXTURE27": 34011,
  "TEXTURE28": 34012,
  "TEXTURE29": 34013,
  "TEXTURE30": 34014,
  "TEXTURE31": 34015,
  "ACTIVE_TEXTURE": 34016,
  "REPEAT": 10497,
  "CLAMP_TO_EDGE": 33071,
  "MIRRORED_REPEAT": 33648,
  "FLOAT_VEC2": 35664,
  "FLOAT_VEC3": 35665,
  "FLOAT_VEC4": 35666,
  "INT_VEC2": 35667,
  "INT_VEC3": 35668,
  "INT_VEC4": 35669,
  "BOOL": 35670,
  "BOOL_VEC2": 35671,
  "BOOL_VEC3": 35672,
  "BOOL_VEC4": 35673,
  "FLOAT_MAT2": 35674,
  "FLOAT_MAT3": 35675,
  "FLOAT_MAT4": 35676,
  "SAMPLER_2D": 35678,
  "SAMPLER_CUBE": 35680,
  "VERTEX_ATTRIB_ARRAY_ENABLED": 34338,
  "VERTEX_ATTRIB_ARRAY_SIZE": 34339,
  "VERTEX_ATTRIB_ARRAY_STRIDE": 34340,
  "VERTEX_ATTRIB_ARRAY_TYPE": 34341,
  "VERTEX_ATTRIB_ARRAY_NORMALIZED": 34922,
  "VERTEX_ATTRIB_ARRAY_POINTER": 34373,
  "VERTEX_ATTRIB_ARRAY_BUFFER_BINDING": 34975,
  "IMPLEMENTATION_COLOR_READ_TYPE": 35738,
  "IMPLEMENTATION_COLOR_READ_FORMAT": 35739,
  "COMPILE_STATUS": 35713,
  "LOW_FLOAT": 36336,
  "MEDIUM_FLOAT": 36337,
  "HIGH_FLOAT": 36338,
  "LOW_INT": 36339,
  "MEDIUM_INT": 36340,
  "HIGH_INT": 36341,
  "FRAMEBUFFER": 36160,
  "RENDERBUFFER": 36161,
  "RGBA4": 32854,
  "RGB5_A1": 32855,
  "RGB565": 36194,
  "DEPTH_COMPONENT16": 33189,
  "STENCIL_INDEX8": 36168,
  "DEPTH_STENCIL": 34041,
  "RENDERBUFFER_WIDTH": 36162,
  "RENDERBUFFER_HEIGHT": 36163,
  "RENDERBUFFER_INTERNAL_FORMAT": 36164,
  "RENDERBUFFER_RED_SIZE": 36176,
  "RENDERBUFFER_GREEN_SIZE": 36177,
  "RENDERBUFFER_BLUE_SIZE": 36178,
  "RENDERBUFFER_ALPHA_SIZE": 36179,
  "RENDERBUFFER_DEPTH_SIZE": 36180,
  "RENDERBUFFER_STENCIL_SIZE": 36181,
  "FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE": 36048,
  "FRAMEBUFFER_ATTACHMENT_OBJECT_NAME": 36049,
  "FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL": 36050,
  "FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE": 36051,
  "COLOR_ATTACHMENT0": 36064,
  "DEPTH_ATTACHMENT": 36096,
  "STENCIL_ATTACHMENT": 36128,
  "DEPTH_STENCIL_ATTACHMENT": 33306,
  "NONE": 0,
  "FRAMEBUFFER_COMPLETE": 36053,
  "FRAMEBUFFER_INCOMPLETE_ATTACHMENT": 36054,
  "FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT": 36055,
  "FRAMEBUFFER_INCOMPLETE_DIMENSIONS": 36057,
  "FRAMEBUFFER_UNSUPPORTED": 36061,
  "FRAMEBUFFER_BINDING": 36006,
  "RENDERBUFFER_BINDING": 36007,
  "MAX_RENDERBUFFER_SIZE": 34024,
  "INVALID_FRAMEBUFFER_OPERATION": 1286,
  "UNPACK_FLIP_Y_WEBGL": 37440,
  "UNPACK_PREMULTIPLY_ALPHA_WEBGL": 37441,
  "CONTEXT_LOST_WEBGL": 37442,
  "UNPACK_COLORSPACE_CONVERSION_WEBGL": 37443,
  "BROWSER_DEFAULT_WEBGL": 37444,
  "RGB8": 32849,
  "RGBA8": 32856
};
  const INVALID_ENUM = 0x0500, INVALID_VALUE = 0x0501, INVALID_OPERATION = 0x0502, OUT_OF_MEMORY = 0x0505;
  const debugRendererInfoPrototype = Object.defineProperties({}, {
    UNMASKED_VENDOR_WEBGL: { value: 0x9245, enumerable: true },
    UNMASKED_RENDERER_WEBGL: { value: 0x9246, enumerable: true },
    [Symbol.toStringTag]: { value: 'WebGLDebugRendererInfo', configurable: true }
  });
  function canvasNid(canvas) { return canvas?._nid ?? canvas?._backingCanvas?._nid; }
  function context(gl) {
    let s = getContextRecord(gl);
    if (!s) {
      s = ops.op_native_webgl_metadata(gl, undefined, 0);
      if (!s) throw new TypeError('Illegal invocation');
      setContextRecord(gl, s);
    }
    return s;
  }
  function objectData(object) {
    let data = getObjectRecord(object);
    if (!data) {
      if (object === null || (typeof object !== 'object' && typeof object !== 'function')) return undefined;
      data = ops.op_native_webgl_metadata(object, undefined, 1);
      if (data) setObjectRecord(object, data);
    }
    return data;
  }
  function error(s, value) { if (!s.lost) s.errors.add(value); }
  // Live contexts in creation order, for Chrome-style eviction: past the
  // active-context bound the oldest context is force-lost (its canvas gets
  // webglcontextlost) instead of the new getContext call failing. Workers
  // share this realm's classes, so a worker context counts here too.
  const liveContexts = [];
  const MAX_LIVE_CONTEXTS = 16;
  function evictOldestContexts() {
    for (let i = liveContexts.length - 1; i >= 0; i--) {
      if (liveContexts[i].lost) liveContexts.splice(i, 1);
    }
    while (liveContexts.length >= MAX_LIVE_CONTEXTS) {
      lose(liveContexts.shift());
    }
  }
  function lose(s) {
    if (s.lost) return;
    s.lost = true;
    s.errors.clear();
    s.lossError = true;
    try { ops.op_native_webgl_destroy(canvasNid(s.canvas), s.frameId); } catch (_) {}
    s.owner.lost(s);
  }
  function alive(s) {
    if (s.lost) return false;
    try {
      if (!ops.op_native_webgl_status(canvasNid(s.canvas), s.frameId)) lose(s);
    } catch (_) { lose(s); }
    return !s.lost;
  }
  function bytes(size) { return new BufferBytes(size); }
  function command(op, words = [], floats = false) {
    const data = bytes(1 + 4 * words.length), view = new BufferView(byteBuffer(data));
    data[0] = op;
    for (let i = 0; i < words.length; i++) {
      if (floats) writeFloat32(view, 1 + 4 * i, words[i], true);
      else writeUint32(view, 1 + 4 * i, words[i], true);
    }
    return data;
  }
  function append(parts) {
    let size = 0;
    for (let i = 0; i < parts.length; i++) size += byteLength(parts[i]);
    const out = bytes(size);
    let offset = 0;
    for (let i = 0; i < parts.length; i++) { setBytes(out, parts[i], offset); offset += byteLength(parts[i]); }
    return out;
  }
  function words(values, floats = false) {
    const data = command(0, values, floats);
    return new BufferBytes(byteBuffer(data), byteOffset(data) + 1, byteLength(data) - 1);
  }
  function named(op, id, name, tail = []) {
    const text = encoder.encode(String(name));
    return append([command(op, [id, text.length]), text, ...tail]);
  }
  function send(s, commands) {
    if (!alive(s)) return null;
    const header = bytes(14), view = new BufferView(byteBuffer(header));
    setBytes(header, [79, 71, 76, 49]);
    writeUint32(view, 4, Math.max(1, s.canvas.width), true);
    writeUint32(view, 8, Math.max(1, s.canvas.height), true);
    writeUint16(view, 12, commands.length, true);
    try {
      const parts = [header];
      for (let i = 0; i < commands.length; i++) parts[i + 1] = commands[i];
      const result = ops.op_native_webgl_execute(canvasNid(s.canvas), s.frameId, append(parts));
      const buffer = byteBuffer(result), start = byteOffset(result), size = byteLength(result);
      const data = new BufferView(buffer, start, size);
      let offset = 0;
      const count = readUint32(data, offset, true); offset += 4;
      for (let i = 0; i < count; i++) {
        offset += 4;
        error(s, readUint32(data, offset, true)); offset += 4;
      }
      const length = readUint32(data, offset, true); offset += 4;
      const replies = [];
      for (let i = 0; i < length; i++) {
        const length = readUint32(data, offset, true); offset += 4;
        replies[i] = new BufferBytes(buffer, start + offset, length); offset += length;
      }
      if (offset !== size) throw new Error('Invalid native graphics response');
      return { replies, ok: count === 0 };
    } catch (_) { lose(s); return null; }
  }
  function invoke(s, data) { return send(s, [data]); }
  function query(s, data) { return invoke(s, data)?.replies[0] || null; }
  function intReply(s, data, fallback = 0) {
    const reply = query(s, data);
    return reply?.length === 4 ? new DataView(reply.buffer, reply.byteOffset, 4).getInt32(0, true) : fallback;
  }
  function present(s) {
    if (!alive(s)) return false;
    try { if (!ops.op_native_webgl_present(canvasNid(s.canvas), s.frameId)) lose(s); }
    catch (_) { lose(s); }
    return !s.lost;
  }
  function damage(s) {
    if (s.framebuffer || s.lost) return;
    try {
      if (!ops.op_native_webgl_mark_dirty(canvasNid(s.canvas), s.frameId)) { lose(s); return; }
    } catch (_) { lose(s); return; }
    if (s.presentQueued) return;
    s.presentQueued = true;
    s.owner.present(s);
  }
  function bufferForTarget(s, target) {
    if (target === 0x8892) return s.arrayBuffer;
    if (target === 0x8893) return s.elementBuffer;
    return s.bufferBindings.get(target) || null;
  }
  function bufferTargetValid(s, target) {
    return target === 0x8892 || target === 0x8893
      || (s.version === 2 && [0x8a11, 0x8c8e, 0x8f36, 0x8f37, 0x88eb, 0x88ec].includes(target));
  }
  function resource(s, object, kind, nullable = false, deleted = false) {
    if (object == null && nullable) return null;
    const data = objectData(object);
    if (object != null && (!data || data.kind !== kind)) throw new TypeError('Expected WebGL' + kind);
    if (!data || data.context !== s) { error(s, INVALID_OPERATION); return undefined; }
    if (data.deleted && !retained(data)) {
      error(s, kind === 'Shader' || kind === 'Program' ? INVALID_VALUE : INVALID_OPERATION); return undefined;
    }
    return data;
  }
  function retained(data) {
    return data.kind === 'Shader' ? data.attachments > 0
      : data.kind === 'Program' && data.context.program === data.object;
  }
  function collectProgram(s, program) {
    const data = objectData(program);
    if (!data || !data.deleted || s.program === program || data.collected) return;
    data.collected = true;
    for (const shader of data.attached) objectData(shader).attachments--;
    data.attached.clear();
  }
  function nameValid(s, name) {
    if (name.length > 256 || /[^\x01-\x7f]/.test(name)) { error(s, INVALID_VALUE); return false; }
    return true;
  }
  function indexValid(s, index) {
    if (!Number.isInteger(index) || index < 0 || index >= s.maxAttributes) { error(s, INVALID_VALUE); return false; }
    return true;
  }
  function signedOffset(value) {
    let offset = Math.trunc(+value);
    if (!Number.isFinite(offset)) return 0;
    if (offset >= 9223372036854775808 || offset < -9223372036854775808) {
      offset %= 18446744073709551616;
      if (offset >= 9223372036854775808) offset -= 18446744073709551616;
      else if (offset < -9223372036854775808) offset += 18446744073709551616;
    }
    return offset;
  }
  function attributeValue(gl, index, components, data, argumentCount, sequence) {
    const s = context(gl);
    if (argumentCount < (sequence ? 2 : components + 1)) throw new TypeError('Missing vertex attribute arguments');
    index >>>= 0;
    const values = [0, 0, 0, 1];
    let count = 0;
    if (sequence && data instanceof Float32Array) {
      count = Math.min(components, data.length);
      for (let i = 0; i < count; i++) values[i] = data[i];
    } else {
      if (data === null || (typeof data !== 'object' && typeof data !== 'function')) throw new TypeError('Expected a float sequence');
      for (const value of data) {
        const number = +value;
        if (count < components) values[count++] = number;
      }
    }
    if (!alive(s)) return;
    if (count < components) { error(s, INVALID_VALUE); return; }
    if (!indexValid(s, index)) return;
    invoke(s, append([command(78, [index]), words(values, true)]));
  }
  function bufferSourceBytes(input, pin = false) {
    const source = ops.op_native_webgl_buffer_source(input, pin);
    if (!source) return null;
    if (source[2] === 0) {
      let resizable = false;
      try { resizable = bufferResizable?.call(source[0]) || false; } catch (_) {}
      if (resizable) throw new TypeError('Resizable buffers are not supported');
      return new BufferBytes(0);
    }
    return new BufferBytes(source[0], source[1], source[2]);
  }
  function viewBytes(data) {
    if (ArrayBuffer.isView(data)) return new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
    if (data instanceof ArrayBuffer) return new Uint8Array(data);
    return null;
  }
  const classes = {};
  for (const kind of ['Buffer', 'Framebuffer', 'Program', 'Query', 'Renderbuffer', 'Sampler', 'Shader', 'Sync', 'Texture', 'TransformFeedback', 'UniformLocation', 'VertexArrayObject']) {
    const cls = class {
      constructor(key, state) {
        if (key !== token) throw new TypeError('Illegal constructor');
        ops.op_native_webgl_metadata(this, state, 1);
        setObjectRecord(this, state);
      }
    };
    Object.defineProperty(cls, 'name', { value: 'WebGL' + kind });
    Object.defineProperty(cls.prototype, Symbol.toStringTag, { value: 'WebGL' + kind, configurable: true });
    classes[kind] = cls;
    globalThis['WebGL' + kind] = cls;
  }
  class WebGLContextEvent extends Event {
    constructor(type, options = {}) {
      super(type, options);
      Object.defineProperty(this, 'statusMessage', { value: String(options?.statusMessage || ''), enumerable: true });
    }
  }
  class WebGLActiveInfo {
    constructor(key, size, type, name) {
      if (key !== token) throw new TypeError('Illegal constructor');
      Object.defineProperties(this, { size: { value: size, enumerable: true }, type: { value: type, enumerable: true }, name: { value: name, enumerable: true } });
    }
  }
  class WebGLShaderPrecisionFormat {
    constructor(key, rangeMin, rangeMax, precision) {
      if (key !== token) throw new TypeError('Illegal constructor');
      Object.defineProperties(this, { rangeMin: { value: rangeMin, enumerable: true }, rangeMax: { value: rangeMax, enumerable: true }, precision: { value: precision, enumerable: true } });
    }
  }
  function create(gl, kind, op, extra = []) {
    const s = context(gl);
    if (!alive(s)) return null;
    const id = (s.next[kind] || 0) + 1;
    if (id > 0xffffffff) { error(s, OUT_OF_MEMORY); return null; }
    s.next[kind] = id;
    if (!invoke(s, command(op, [id, ...extra]))?.ok) return null;
    const object = s.owner.resource(kind, { __proto__: recordPrototype, context: s, kind, id, deleted: false, ...kind === 'Program' ? { generation: 0, attached: new Set() } : {} });
    objectData(object).object = object;
    return object;
  }
  function remove(gl, object, kind, op) {
    const s = context(gl);
    if (!alive(s) || object == null) return;
    const raw = objectData(object);
    if (raw?.context === s && raw.kind === kind && raw.deleted) return;
    const data = resource(s, object, kind, false, true);
    if (!data) return;
    if (invoke(s, command(op, [data.id]))?.ok) {
      data.deleted = true;
      if (kind === 'Program') collectProgram(s, object);
      return true;
    }
  }
  function parameter(s, pname) {
    const reply = query(s, command(61, [pname]));
    if (!reply || reply.length !== 264) return null;
    const view = new DataView(reply.buffer, reply.byteOffset, reply.byteLength);
    const kind = view.getUint32(0, true), count = view.getUint32(4, true);
    if (kind === 4) return decoder.decode(reply.subarray(8, 8 + count));
    const out = [];
    for (let i = 0; i < count; i++) out.push(kind === 2 ? view.getFloat32(8 + i * 4, true) : view.getInt32(8 + i * 4, true));
    if (kind === 3) return count === 1 ? !!out[0] : s.owner.array(out.map(Boolean));
    if (count === 1) return out[0];
    return kind === 2 ? s.owner.floatArray(out) : s.owner.intArray(out);
  }
  function uniform(s, location) {
    if (location === null) return null;
    const data = resource(s, location, 'UniformLocation');
    if (!data) return undefined;
    const program = objectData(data.program);
    if (data.program !== s.program || data.generation !== program.generation) { error(s, INVALID_OPERATION); return undefined; }
    return data;
  }
  function uniformFloats(gl, location, components, data) {
    const s = context(gl);
    if (!alive(s)) return;
    const target = uniform(s, location);
    if (!target) return;
    const values = Array.from(data, Number);
    if (!values.length) return;
    if (values.length % components || values.length > 4096) { error(s, INVALID_VALUE); return; }
    invoke(s, named(68, objectData(target.program).id, target.name, [words([components, values.length]), words(values, true)]));
  }
  function uniformIntegers(gl, location, components, data, argumentCount, sequence) {
    const s = context(gl);
    if (argumentCount < (sequence ? 2 : components + 1)) throw new TypeError('Missing uniform arguments');
    if (location != null && objectData(location)?.kind !== 'UniformLocation') throw new TypeError('Expected WebGLUniformLocation');
    let values;
    if (sequence && data instanceof Int32Array) {
      values = data;
    } else {
      if (data === null || (typeof data !== 'object' && typeof data !== 'function')) throw new TypeError('Expected an integer sequence');
      values = [];
      for (const value of data) {
        if (values.length === 4096) { error(s, INVALID_VALUE); return; }
        values.push(value | 0);
      }
    }
    if (!alive(s)) return;
    if (!values.length || values.length > 4096) { error(s, INVALID_VALUE); return; }
    const target = uniform(s, location ?? null);
    if (!target) return;
    if (values.length % components) { error(s, INVALID_VALUE); return; }
    invoke(s, named(77, objectData(target.program).id, target.name, [words([components, values.length]), words(values)]));
  }
  function matrix(gl, location, transpose, data, dimension) {
    const s = context(gl);
    if (!alive(s)) return;
    const target = uniform(s, location);
    if (!target) return;
    if (transpose) { error(s, INVALID_VALUE); return; }
    const values = Array.from(data, Number);
    if (!values.length) return;
    if (values.length % (dimension * dimension) || values.length > 4096) { error(s, INVALID_VALUE); return; }
    invoke(s, named(34, objectData(target.program).id, target.name, [words([dimension, 0, values.length]), words(values, true)]));
  }
  const COMPRESSED_FORMATS = {
    WEBGL_compressed_texture_s3tc: [0x83f0, 0x83f1, 0x83f2, 0x83f3],
    WEBGL_compressed_texture_s3tc_srgb: [0x8c4c, 0x8c4d, 0x8c4e, 0x8c4f],
    WEBGL_compressed_texture_etc1: [0x8d64],
    WEBGL_compressed_texture_astc: [0x93b0, 0x93b1, 0x93b2, 0x93b3, 0x93b4, 0x93b5, 0x93b6, 0x93b7, 0x93b8, 0x93b9, 0x93ba, 0x93bb, 0x93bc, 0x93bd],
  };
  function extensionEnabled(s, name) { return !!s.extensions?.[name]; }
  const GL_EXTENSION_CODES = {
    OES_vertex_array_object: 0, ANGLE_instanced_arrays: 1, OES_standard_derivatives: 2,
    EXT_texture_filter_anisotropic: 3, WEBGL_compressed_texture_s3tc: 4,
    WEBGL_compressed_texture_s3tc_srgb: 5, WEBGL_compressed_texture_etc1: 6,
    WEBGL_compressed_texture_astc: 7, WEBGL_draw_buffers: 8, OES_texture_float: 9,
    OES_texture_float_linear: 10, OES_texture_half_float: 11, OES_texture_half_float_linear: 12,
    EXT_frag_depth: 13, EXT_shader_texture_lod: 14, WEBGL_depth_texture: 15, EXT_blend_minmax: 16,
    EXT_color_buffer_half_float: 17, WEBGL_color_buffer_float: 18, EXT_sRGB: 19,
    OES_element_index_uint: 20, OES_fbo_render_mipmap: 21,
    EXT_color_buffer_float: 18, EXT_texture_compression_rgtc: 22, EXT_texture_compression_bptc: 23,
  };
  const V2_ONLY_EXTENSIONS = ['EXT_color_buffer_float', 'EXT_texture_compression_rgtc', 'EXT_texture_compression_bptc'];
  const V2_EXTENSION_NAMES = [
    'EXT_color_buffer_float', 'EXT_texture_compression_bptc', 'EXT_texture_compression_rgtc',
    'EXT_texture_filter_anisotropic', 'OES_texture_float_linear',
    'WEBGL_compressed_texture_astc', 'WEBGL_compressed_texture_etc1',
    'WEBGL_compressed_texture_s3tc_srgb', 'WEBGL_debug_renderer_info',
    'WEBGL_debug_shaders', 'WEBGL_lose_context',
  ];
  function extensionGranted(s, name) {
    const code = GL_EXTENSION_CODES[name];
    if (code === undefined) return true;
    s.granted ||= { __proto__: recordPrototype };
    if (!(name in s.granted)) s.granted[name] = !!intReply(s, command(101, [code]));
    return s.granted[name];
  }
  const EXTENSION_FACTORIES = {
    ANGLE_instanced_arrays(gl, s) {
      return {
        VERTEX_ATTRIB_ARRAY_DIVISOR_ANGLE: 0x88fe,
        drawArraysInstancedANGLE(mode, first, count, instances) {
          if (!alive(s)) return;
          mode >>>= 0; first |= 0; count |= 0; instances |= 0;
          if (mode > 6) { error(s, INVALID_ENUM); return; }
          if (first < 0 || count < 0 || instances < 0) { error(s, INVALID_VALUE); return; }
          if (!s.program) { error(s, INVALID_OPERATION); return; }
          if (invoke(s, command(91, [mode, first, count, instances]))?.ok) damage(s);
        },
        drawElementsInstancedANGLE(mode, count, type, offset, instances) {
          if (!alive(s)) return;
          mode >>>= 0; count |= 0; type >>>= 0; instances |= 0;
          offset = Math.trunc(Number(offset)); if (!Number.isFinite(offset)) offset = 0;
          const uint = extensionEnabled(s, 'OES_element_index_uint');
          if (mode > 6 || (type !== 0x1401 && type !== 0x1403 && !(uint && type === 0x1405))) { error(s, INVALID_ENUM); return; }
          if (count < 0 || offset < 0 || instances < 0) { error(s, INVALID_VALUE); return; }
          const b = resource(s, s.elementBuffer, 'Buffer'); if (!b || !s.program) { error(s, INVALID_OPERATION); return; }
          const size = type === 0x1401 ? 1 : type === 0x1403 ? 2 : 4;
          if (offset % size) { error(s, INVALID_OPERATION); return; }
          if (count && offset + count * size > (b.size || 0)) { error(s, INVALID_OPERATION); return; }
          if (invoke(s, command(92, [b.id, mode, count, type, offset, instances]))?.ok) damage(s);
        },
        vertexAttribDivisorANGLE(index, divisor) {
          if (!alive(s)) return;
          index >>>= 0; divisor >>>= 0;
          if (!indexValid(s, index)) return;
          invoke(s, command(93, [index, divisor]));
        },
      };
    },
    EXT_blend_minmax() { return { MIN_EXT: 0x8007, MAX_EXT: 0x8008 }; },
    EXT_color_buffer_half_float() {
      return { RGBA16F_EXT: 0x881a, RGB16F_EXT: 0x881b, FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT: 0x8211, UNSIGNED_NORMALIZED_EXT: 0x8c17 };
    },
    EXT_frag_depth() { return {}; },
    EXT_shader_texture_lod() { return {}; },
    EXT_texture_filter_anisotropic() { return { TEXTURE_MAX_ANISOTROPY_EXT: 0x84fe, MAX_TEXTURE_MAX_ANISOTROPY_EXT: 0x84ff }; },
    EXT_sRGB() {
      return { SRGB_EXT: 0x8c40, SRGB_ALPHA_EXT: 0x8c42, SRGB8_ALPHA8_EXT: 0x8c43, FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING_EXT: 0x8210 };
    },
    OES_element_index_uint() { return {}; },
    OES_fbo_render_mipmap() { return {}; },
    OES_standard_derivatives() { return { FRAGMENT_SHADER_DERIVATIVE_HINT_OES: 0x8b8b }; },
    OES_texture_float() { return {}; },
    OES_texture_float_linear() { return {}; },
    OES_texture_half_float() { return { HALF_FLOAT_OES: 0x8d61 }; },
    OES_texture_half_float_linear() { return {}; },
    OES_vertex_array_object(gl, s) {
      return {
        VERTEX_ARRAY_BINDING_OES: 0x85b5,
        createVertexArrayOES() { return create(gl, 'VertexArrayObject', 94); },
        bindVertexArrayOES(vao) {
          if (!alive(s)) return;
          const d = resource(s, vao, 'VertexArrayObject', true); if (d === undefined) return;
          if (invoke(s, command(95, [d?.id || 0]))?.ok) s.vertexArray = vao;
        },
        deleteVertexArrayOES(vao) {
          if (remove(gl, vao, 'VertexArrayObject', 96) && s.vertexArray === vao) s.vertexArray = null;
        },
        isVertexArrayOES(vao) {
          if (!alive(s)) return false;
          const d = resource(s, vao, 'VertexArrayObject', false, true);
          if (!d || d.deleted) return false;
          return !!intReply(s, command(97, [d.id]));
        },
      };
    },
    WEBGL_color_buffer_float() {
      return { RGBA32F_EXT: 0x8814, FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT: 0x8211, UNSIGNED_NORMALIZED_EXT: 0x8c17 };
    },
    EXT_color_buffer_float() {
      return { RGBA32F_EXT: 0x8814, RGB32F_EXT: 0x8815, RGBA16F_EXT: 0x881a, RGB16F_EXT: 0x881b, R11F_G11F_B10F_EXT: 0x8c3a, FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE_EXT: 0x8211, UNSIGNED_NORMALIZED_EXT: 0x8c17 };
    },
    EXT_texture_compression_rgtc() {
      return { COMPRESSED_RED_RGTC1_EXT: 0x8dbb, COMPRESSED_SIGNED_RED_RGTC1_EXT: 0x8dbc, COMPRESSED_RG_RGTC2_EXT: 0x8dbd, COMPRESSED_SIGNED_RG_RGTC2_EXT: 0x8dbe };
    },
    EXT_texture_compression_bptc() {
      return { COMPRESSED_RGBA_BPTC_UNORM_EXT: 0x8e8c, COMPRESSED_SRGB_ALPHA_BPTC_UNORM_EXT: 0x8e8d, COMPRESSED_RGB_BPTC_SIGNED_FLOAT_EXT: 0x8e8e, COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT: 0x8e8f };
    },
    WEBGL_compressed_texture_astc() {
      const names = ['4x4', '5x4', '5x5', '6x5', '6x6', '8x5', '8x6', '8x8', '10x5', '10x6', '10x8', '10x10', '12x10', '12x12'];
      const ext = {};
      names.forEach((name, i) => { ext['COMPRESSED_RGBA_ASTC_' + name + '_KHR'] = 0x93b0 + i; });
      return ext;
    },
    WEBGL_compressed_texture_etc1() { return { COMPRESSED_RGB_ETC1_WEBGL: 0x8d64 }; },
    WEBGL_compressed_texture_s3tc() {
      return { COMPRESSED_RGB_S3TC_DXT1_EXT: 0x83f0, COMPRESSED_RGBA_S3TC_DXT1_EXT: 0x83f1, COMPRESSED_RGBA_S3TC_DXT3_EXT: 0x83f2, COMPRESSED_RGBA_S3TC_DXT5_EXT: 0x83f3 };
    },
    WEBGL_compressed_texture_s3tc_srgb() {
      return { COMPRESSED_SRGB_S3TC_DXT1_EXT: 0x8c4c, COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT: 0x8c4d, COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT: 0x8c4e, COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT: 0x8c4f };
    },
    WEBGL_debug_renderer_info(gl, s) { return s.debugRendererInfo ||= s.owner.debugRendererInfo(); },
    WEBGL_debug_shaders(gl, s) {
      return {
        getTranslatedShaderSource(shader) {
          if (!alive(s)) return null;
          const d = resource(s, shader, 'Shader', false, true); if (!d) return null;
          return d.source ?? '';
        },
      };
    },
    WEBGL_depth_texture() { return { UNSIGNED_INT_24_8_WEBGL: 0x84fa }; },
    WEBGL_draw_buffers(gl, s) {
      const ext = { MAX_COLOR_ATTACHMENTS_WEBGL: 0x8cdf, MAX_DRAW_BUFFERS_WEBGL: 0x8824 };
      for (let i = 0; i < 16; i++) {
        ext['COLOR_ATTACHMENT' + i + '_WEBGL'] = 0x8ce0 + i;
        ext['DRAW_BUFFER' + i + '_WEBGL'] = 0x8825 + i;
      }
      ext.drawBuffersWEBGL = buffers => {
        if (!alive(s)) return;
        const values = Array.from(buffers, value => value >>> 0);
        if (!values.length || values.length > 16 || values.some(value => !(value === 0 || value === 0x0404 || value === 0x0405 || (value >= 0x8ce0 && value <= 0x8cef)))) { error(s, INVALID_ENUM); return; }
        if (invoke(s, command(98, [values.length, ...values]))?.ok) s.drawBuffers = values;
      };
      return ext;
    },
    WEBGL_lose_context(gl, s) {
      return {
        loseContext() { lose(s); },
        restoreContext() {},
      };
    },
  };
  class WebGLRenderingContext {
    constructor(key, state) {
      if (key !== token) throw new TypeError('Illegal constructor');
      ops.op_native_webgl_metadata(this, state, 0);
      setContextRecord(this, state);
    }
    get canvas() { return context(this).canvas; }
    get drawingBufferWidth() { const s = context(this); return alive(s) ? Math.max(1, s.canvas.width) : 0; }
    get drawingBufferHeight() { const s = context(this); return alive(s) ? Math.max(1, s.canvas.height) : 0; }
    getContextAttributes() { const s = context(this); return alive(s) ? { ...s.attributes } : null; }
    isContextLost() { return !alive(context(this)); }
    getSupportedExtensions() {
      const s = context(this);
      if (!alive(s)) return null;
      const names = s.version === 2 ? V2_EXTENSION_NAMES
        : Object.keys(EXTENSION_FACTORIES).filter(name => !V2_ONLY_EXTENSIONS.includes(name));
      return s.owner.array(names.filter(name => extensionGranted(s, name)));
    }
    getExtension(name) {
      const s = context(this);
      if (arguments.length === 0) throw new TypeError('getExtension requires an extension name');
      name = `${name}`.replace(/[A-Z]/g, letter => String.fromCharCode(letter.charCodeAt(0) + 32));
      if (!alive(s)) return null;
      const names = s.version === 2 ? V2_EXTENSION_NAMES
        : Object.keys(EXTENSION_FACTORIES).filter(key => !V2_ONLY_EXTENSIONS.includes(key));
      const canonical = names.find(key => key.replace(/[A-Z]/g, letter => String.fromCharCode(letter.charCodeAt(0) + 32)) === name);
      if (!canonical || !extensionGranted(s, canonical)) return null;
      s.extensions ||= { __proto__: recordPrototype };
      return s.extensions[canonical] ||= EXTENSION_FACTORIES[canonical](this, s);
    }
    getError() {
      const s = context(this);
      if (!alive(s)) { const code = s.lossError ? 0x9242 : 0; s.lossError = false; return code; }
      const result = send(s, Array.from({ length: 6 }, () => command(58)));
      if (result) for (const reply of result.replies) {
        const value = new DataView(reply.buffer, reply.byteOffset, reply.byteLength).getUint32(0, true);
        if (value) s.errors.add(value);
      }
      const code = s.errors.values().next().value || 0;
      s.errors.delete(code); return code;
    }
    getParameter(pname) {
      const s = context(this);
      if (arguments.length < 1) throw new TypeError('Missing parameter name');
      pname >>>= 0;
      if (!alive(s)) return null;
      if (pname === 0x9245 || pname === 0x9246) {
        if (!s.debugRendererInfo) { error(s, INVALID_ENUM); return null; }
        // The identity's recorded GPU, not the helper's software renderer:
        // a SwiftShader string under a Windows/macOS identity is a tell.
        const identity = typeof _identityValue === 'function'
          ? _identityValue(pname === 0x9245 ? 'gpuVendor' : 'gpuRenderer')
          : null;
        // An explicit empty string is the diag empty-WebGL arm; it
        // must not fall through to the helper's SwiftShader string.
        return identity === '' ? ''
          : identity || parameter(s, pname === 0x9245 ? 0x1f00 : 0x1f01);
      }
      if (pname === 0x1f00) return 'WebKit';
      if (pname === 0x1f01) return 'WebKit WebGL';
      const bindings = { 0x8894: s.arrayBuffer, 0x8895: s.elementBuffer, 0x8b8d: s.program,
        0x8ca6: s.framebuffer, 0x8ca7: s.renderbuffer, 0x8069: s.textures.get(s.activeTexture) || null };
      if (s.version === 2) {
        bindings[0x8caa] = s.readFramebuffer || null;
        bindings[0x806a] = s.textures3d.get(s.activeTexture) || null;
        bindings[0x8c1d] = s.texturesArray.get(s.activeTexture) || null;
        bindings[0x8919] = s.samplers.get(s.activeTexture) || null;
        bindings[0x8e25] = s.transformFeedback || null;
        bindings[0x8a28] = s.bufferBindings.get(0x8a11) || null;
        bindings[0x8c8f] = s.bufferBindings.get(0x8c8e) || null;
        bindings[0x8f36] = s.bufferBindings.get(0x8f36) || null;
        bindings[0x8f37] = s.bufferBindings.get(0x8f37) || null;
        bindings[0x88ed] = s.bufferBindings.get(0x88eb) || null;
        bindings[0x88ec] = s.bufferBindings.get(0x88ec) || null;
        if (pname === 0x0c02) return s.readBuffer ?? (s.readFramebuffer ? 0x8ce0 : 0x0405);
        if (pname === 0x8c89) return false;
        if (pname === 0x8e23) return s.tfPaused;
        if (pname === 0x8e24) return s.tfActive;
      }
      if (Object.hasOwn(bindings, pname)) return bindings[pname];
      if (pname === 0x84e0) return 0x84c0 + s.activeTexture;
      if (pname === 0x86a3) {
        const formats = [];
        for (const name of Object.keys(COMPRESSED_FORMATS)) {
          if (extensionEnabled(s, name)) formats.push(...COMPRESSED_FORMATS[name]);
        }
        return s.owner.uintArray(formats);
      }
      if (pname === 0x84ff) {
        if (!extensionEnabled(s, 'EXT_texture_filter_anisotropic')) { error(s, INVALID_ENUM); return null; }
        return parameter(s, pname);
      }
      if (pname === 0x8b8b) {
        if (s.version !== 2 && !extensionEnabled(s, 'OES_standard_derivatives')) { error(s, INVALID_ENUM); return null; }
        return parameter(s, pname);
      }
      if (pname === 0x85b5) {
        if (s.version !== 2 && !extensionEnabled(s, 'OES_vertex_array_object')) { error(s, INVALID_ENUM); return null; }
        return s.vertexArray || null;
      }
      if (pname === 0x8824 || pname === 0x8cdf) {
        if (s.version !== 2 && !extensionEnabled(s, 'WEBGL_draw_buffers')) { error(s, INVALID_ENUM); return null; }
        return parameter(s, pname);
      }
      if (pname >= 0x8825 && pname <= 0x8834) {
        if (s.version !== 2 && !extensionEnabled(s, 'WEBGL_draw_buffers')) { error(s, INVALID_ENUM); return null; }
        const index = pname - 0x8825;
        if (s.drawBuffers) return s.drawBuffers[index] ?? 0;
        return index === 0 ? (s.framebuffer ? 0x8ce0 : 0x0405) : 0;
      }
      if (pname === 0x9247 && s.version === 2) return 0;
      if (pname === 0x9240) return s.unpackFlip;
      if (pname === 0x9241) return s.unpackPremultiply;
      if (pname === 0x9243) return s.unpackColorSpace;
      if (pname === 0x0d05) return s.packAlignment;
      if (pname === 0x0cf5) return s.unpackAlignment;
      if (pname === 0x1f03) { error(s, INVALID_ENUM); return null; }
      const value = parameter(s, pname);
      if ([0x0b93, 0x0b98, 0x8ca4, 0x8ca5].includes(pname) && value !== null) return value >>> 0;
      if (pname === 0x1f02 && typeof value === 'string') return s.version === 2 ? 'WebGL 2.0 (OpenGL ES 3.0 Chromium)' : 'WebGL 1.0 (OpenGL ES 2.0 Chromium)';
      if (pname === 0x8b8c && typeof value === 'string') return s.version === 2 ? 'WebGL GLSL ES 3.00 (OpenGL ES GLSL ES 3.0 Chromium)' : 'WebGL GLSL ES 1.0 (OpenGL ES GLSL ES 1.0 Chromium)';
      return value;
    }
    createShader(type) {
      const s = context(this); type >>>= 0;
      if (type !== 0x8b31 && type !== 0x8b30) { error(s, INVALID_ENUM); return null; }
      const shader = create(this, 'Shader', 3, [type]);
      if (shader) assignRecord(objectData(shader), { type, source: '', attachments: 0 });
      return shader;
    }
    shaderSource(shader, source) {
      const s = context(this); if (!alive(s)) return;
      const data = resource(s, shader, 'Shader'); if (!data) return;
      source = String(source); const text = encoder.encode(source);
      if (text.length > 65536) { error(s, OUT_OF_MEMORY); return; }
      if (invoke(s, append([command(4, [data.id, text.length]), text]))?.ok) data.source = source;
    }
    compileShader(shader) { const s = context(this); if (!alive(s)) return; const data = resource(s, shader, 'Shader'); if (data) invoke(s, command(5, [data.id])); }
    getShaderParameter(shader, pname) {
      const s = context(this); if (!alive(s)) return null;
      const data = resource(s, shader, 'Shader', false, true); if (!data) return null;
      if (pname === 0x8b80) return data.deleted;
      if (pname === 0x8b4f) return data.type;
      if (pname !== 0x8b81) { error(s, INVALID_ENUM); return null; }
      return !!intReply(s, command(65, [data.id, pname]));
    }
    getShaderSource(shader) { const s = context(this); if (!alive(s)) return null; return resource(s, shader, 'Shader', false, true)?.source ?? null; }
    getShaderInfoLog(shader) { return infoLog(this, shader, 'Shader', 8); }
    deleteShader(shader) { remove(this, shader, 'Shader', 7); }
    isShader(shader) { return isResource(this, shader, 'Shader'); }
    createProgram() { return create(this, 'Program', 9); }
    attachShader(program, shader) {
      const s = context(this); if (!alive(s)) return;
      const p = resource(s, program, 'Program'), sh = resource(s, shader, 'Shader'); if (!p || !sh) return;
      if (p.attached.has(shader)) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(10, [p.id, sh.id]))?.ok) { p.attached.add(shader); sh.attachments++; }
    }
    detachShader(program, shader) {
      const s = context(this); if (!alive(s)) return;
      const p = resource(s, program, 'Program'), sh = resource(s, shader, 'Shader', false, true); if (!p || !sh) return;
      if (!p.attached.has(shader)) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(11, [p.id, sh.id]))?.ok) { p.attached.delete(shader); sh.attachments--; }
    }
    getAttachedShaders(program) { const s = context(this); if (!alive(s)) return null; const p = resource(s, program, 'Program'); return p ? s.owner.array(p.attached) : null; }
    linkProgram(program) {
      const s = context(this); if (!alive(s)) return;
      const p = resource(s, program, 'Program'); if (!p) return;
      p.generation++; invoke(s, command(12, [p.id]));
    }
    useProgram(program) {
      const s = context(this); if (!alive(s)) return;
      const p = resource(s, program, 'Program', true); if (p === undefined) return;
      if (invoke(s, command(16, [p?.id || 0]))?.ok) { const previous = s.program; s.program = program; collectProgram(s, previous); }
    }
    getProgramParameter(program, pname) {
      const s = context(this); if (!alive(s)) return null;
      const p = resource(s, program, 'Program', false, true); if (!p) return null;
      if (pname === 0x8b80) return p.deleted;
      if (![0x8b82, 0x8b83, 0x8b85, 0x8b86, 0x8b89].includes(pname)
        && !(s.version === 2 && [0x8a35, 0x8a36, 0x8c7f, 0x8c76, 0x8c83].includes(pname))) { error(s, INVALID_ENUM); return null; }
      const value = intReply(s, command(64, [p.id, pname]));
      return pname === 0x8b82 || pname === 0x8b83 ? !!value : value;
    }
    getProgramInfoLog(program) { return infoLog(this, program, 'Program', 14); }
    deleteProgram(program) { remove(this, program, 'Program', 15); }
    isProgram(program) { return isResource(this, program, 'Program'); }
    bindAttribLocation(program, index, name) {
      const s = context(this); if (!alive(s)) return;
      const p = resource(s, program, 'Program'); name = String(name);
      if (!p || !indexValid(s, index) || !nameValid(s, name)) return;
      if (name.startsWith('gl_')) { error(s, INVALID_OPERATION); return; }
      const text = encoder.encode(name);
      invoke(s, append([command(17, [p.id, index, text.length]), text]));
    }
    getAttribLocation(program, name) { return locationQuery(this, program, name, 62); }
    getUniformLocation(program, name) {
      const s = context(this); if (!alive(s)) return null;
      const location = locationQuery(this, program, name, 63); if (location < 0) return null;
      const p = objectData(program);
      return s.owner.resource('UniformLocation', { __proto__: recordPrototype, context: s, kind: 'UniformLocation', program, name: String(name), generation: p.generation, location, deleted: false });
    }
    getActiveAttrib(program, index) { return activeInfo(this, program, index, false); }
    getActiveUniform(program, index) { return activeInfo(this, program, index, true); }
    getShaderPrecisionFormat(shaderType, precisionType) {
      const s = context(this); if (!alive(s)) return null;
      if (![0x8b30, 0x8b31].includes(shaderType) || ![0x8df0, 0x8df1, 0x8df2, 0x8df3, 0x8df4, 0x8df5].includes(precisionType)) { error(s, INVALID_ENUM); return null; }
      const reply = query(s, command(67, [shaderType, precisionType])); if (reply?.length !== 12) return null;
      const v = new DataView(reply.buffer, reply.byteOffset, reply.byteLength);
      return s.owner.precision(v.getInt32(0, true), v.getInt32(4, true), v.getInt32(8, true));
    }
    uniform1i(location, value) {
      const s = context(this); if (!alive(s)) return;
      const target = uniform(s, location); if (!target) return;
      invoke(s, named(29, objectData(target.program).id, target.name, [words([value | 0])]));
    }
    uniform1iv(location, values) { uniformIntegers(this, location, 1, values, arguments.length, true); }
    uniform2i(location, x, y) { uniformIntegers(this, location, 2, [x, y], arguments.length, false); }
    uniform3i(location, x, y, z) { uniformIntegers(this, location, 3, [x, y, z], arguments.length, false); }
    uniform4i(location, x, y, z, w) { uniformIntegers(this, location, 4, [x, y, z, w], arguments.length, false); }
    uniform2iv(location, values) { uniformIntegers(this, location, 2, values, arguments.length, true); }
    uniform3iv(location, values) { uniformIntegers(this, location, 3, values, arguments.length, true); }
    uniform4iv(location, values) { uniformIntegers(this, location, 4, values, arguments.length, true); }
    uniform1f(location, x) { uniformFloats(this, location, 1, [x]); }
    uniform2f(location, x, y) { uniformFloats(this, location, 2, [x, y]); }
    uniform3f(location, x, y, z) { uniformFloats(this, location, 3, [x, y, z]); }
    uniform4f(location, x, y, z, w) { uniformFloats(this, location, 4, [x, y, z, w]); }
    uniform1fv(location, values) { uniformFloats(this, location, 1, values); }
    uniform2fv(location, values) { uniformFloats(this, location, 2, values); }
    uniform3fv(location, values) { uniformFloats(this, location, 3, values); }
    uniform4fv(location, values) { uniformFloats(this, location, 4, values); }
    uniformMatrix2fv(location, transpose, values) { matrix(this, location, transpose, values, 2); }
    uniformMatrix3fv(location, transpose, values) { matrix(this, location, transpose, values, 3); }
    uniformMatrix4fv(location, transpose, values) { matrix(this, location, transpose, values, 4); }
    createBuffer() { return create(this, 'Buffer', 18); }
    bindBuffer(target, buffer) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      const extra = s.version === 2 ? [0x8a11, 0x8c8e, 0x8f36, 0x8f37, 0x88eb, 0x88ec] : [];
      if (target !== 0x8892 && target !== 0x8893 && !extra.includes(target)) { error(s, INVALID_ENUM); return; }
      const b = resource(s, buffer, 'Buffer', true); if (b === undefined) return;
      if (b && b.target && b.target !== target) { error(s, INVALID_OPERATION); return; }
      if (b) { b.target = target; b.bound = true; }
      if (target === 0x8892) s.arrayBuffer = buffer;
      else if (target === 0x8893) s.elementBuffer = buffer;
      else if (buffer) s.bufferBindings.set(target, buffer);
      else s.bufferBindings.delete(target);
    }
    bufferData(target, input, usage) {
      const s = context(this);
      if (arguments.length < 3) throw new TypeError('Missing buffer allocation arguments');
      target >>>= 0;
      const pin = usage !== null && (typeof usage === 'object' || typeof usage === 'function');
      let source = null;
      try {
        if (input !== null && (typeof input === 'object' || typeof input === 'function'))
          source = bufferSourceBytes(input, pin);
        let size = input == null || source ? 0 : signedOffset(input);
        usage >>>= 0;
        if (!alive(s)) return;
        if (input == null) { error(s, INVALID_VALUE); return; }
        const usages = s.version === 2
          ? [0x88e0, 0x88e1, 0x88e2, 0x88e4, 0x88e5, 0x88e6, 0x88e8, 0x88e9, 0x88ea]
          : [0x88e0, 0x88e4, 0x88e8];
        if (!bufferTargetValid(s, target) || !usages.includes(usage)) { error(s, INVALID_ENUM); return; }
        const b = resource(s, bufferForTarget(s, target), 'Buffer'); if (!b) return;
        if (source) size = byteLength(source);
        if (size < 0) { error(s, INVALID_VALUE); return; }
        if (size > 131072) { error(s, OUT_OF_MEMORY); return; }
        const data = source || bytes(size);
        const payload = target === 0x8892 ? command(19, [b.id, size])
          : target === 0x8893 ? command(31, [b.id, size])
          : command(125, [b.id, target, size]);
        if (invoke(s, append([payload, data]))?.ok) assignRecord(b, { size, usage });
      } finally {
        if (pin && source) ops.op_native_webgl_release_buffer(source);
      }
    }
    bufferSubData(target, offset, input) {
      const s = context(this);
      if (arguments.length < 3) throw new TypeError('Missing buffer upload arguments');
      target >>>= 0;
      offset = signedOffset(offset);
      const data = bufferSourceBytes(input);
      if (!data) throw new TypeError('Expected a BufferSource');
      if (!alive(s)) return;
      if (!bufferTargetValid(s, target)) { error(s, INVALID_ENUM); return; }
      const b = resource(s, bufferForTarget(s, target), 'Buffer'); if (!b) return;
      if (offset > 0x7fffffff) { error(s, INVALID_OPERATION); return; }
      const size = b.size || 0, length = byteLength(data);
      if (offset < 0 || offset > size || length > size - offset) { error(s, INVALID_VALUE); return; }
      invoke(s, append([command(81, [b.id, target, offset, length]), data]));
    }
    getBufferParameter(target, pname) {
      const s = context(this); if (!alive(s)) return null;
      target >>>= 0;
      if (!bufferTargetValid(s, target)) { error(s, INVALID_ENUM); return null; }
      const b = resource(s, bufferForTarget(s, target), 'Buffer'); if (!b) return null;
      if (pname === 0x8764) return b.size || 0;
      if (pname === 0x8765) return b.usage || 0x88e4;
      error(s, INVALID_ENUM); return null;
    }
    deleteBuffer(buffer) {
      const s = context(this); remove(this, buffer, 'Buffer', 20);
      if (objectData(buffer)?.deleted) {
        if (s.arrayBuffer === buffer) s.arrayBuffer = null;
        if (s.elementBuffer === buffer) s.elementBuffer = null;
        for (const [target, bound] of s.bufferBindings) if (bound === buffer) s.bufferBindings.delete(target);
        for (const [key, entry] of s.indexedBindings) if (entry.buffer === buffer) s.indexedBindings.delete(key);
      }
    }
    isBuffer(buffer) { return isResource(this, buffer, 'Buffer'); }
    vertexAttrib1f(index, x) { attributeValue(this, index, 1, [x], arguments.length, false); }
    vertexAttrib2f(index, x, y) { attributeValue(this, index, 2, [x, y], arguments.length, false); }
    vertexAttrib3f(index, x, y, z) { attributeValue(this, index, 3, [x, y, z], arguments.length, false); }
    vertexAttrib4f(index, x, y, z, w) { attributeValue(this, index, 4, [x, y, z, w], arguments.length, false); }
    vertexAttrib1fv(index, values) { attributeValue(this, index, 1, values, arguments.length, true); }
    vertexAttrib2fv(index, values) { attributeValue(this, index, 2, values, arguments.length, true); }
    vertexAttrib3fv(index, values) { attributeValue(this, index, 3, values, arguments.length, true); }
    vertexAttrib4fv(index, values) { attributeValue(this, index, 4, values, arguments.length, true); }
    vertexAttribPointer(index, size, type, normalized, stride, offset) {
      const s = context(this);
      if (arguments.length < 6) throw new TypeError('Missing vertex attribute pointer arguments');
      index >>>= 0; size |= 0; type >>>= 0; normalized = !!normalized; stride |= 0;
      offset = signedOffset(offset);
      if (!alive(s) || !indexValid(s, index)) return;
      if (offset < 0) { error(s, INVALID_VALUE); return; }
      if (offset > 0x7fffffff || !s.arrayBuffer && offset !== 0) { error(s, INVALID_OPERATION); return; }
      const elementSize = type === 0x1406 ? 4 : type === 0x1402 || type === 0x1403 ? 2
        : type === 0x1400 || type === 0x1401 ? 1 : 0;
      if (!elementSize) { error(s, INVALID_ENUM); return; }
      if (size < 1 || size > 4 || stride < 0 || stride > 255) { error(s, INVALID_VALUE); return; }
      if (stride % elementSize || offset % elementSize) { error(s, INVALID_OPERATION); return; }
      const b = resource(s, s.arrayBuffer, 'Buffer', true); if (b === undefined) return;
      if (invoke(s, command(83, [index, b?.id || 0, size, type, +normalized, stride, offset]))?.ok)
        s.attributesState.set(index, { buffer: s.arrayBuffer || null, size, type, normalized, stride, offset });
    }
    enableVertexAttribArray(index) { attributeEnable(this, index, true, arguments.length); }
    disableVertexAttribArray(index) { attributeEnable(this, index, false, arguments.length); }
    getVertexAttrib(index, pname) {
      const s = context(this);
      if (arguments.length < 2) throw new TypeError('getVertexAttrib requires an index and parameter');
      index >>>= 0; pname >>>= 0;
      if (!alive(s) || !indexValid(s, index)) return null;
      if (pname === 0x8626) {
        const reply = query(s, command(79, [index]));
        if (reply?.length !== 16) return null;
        const view = new DataView(reply.buffer, reply.byteOffset, reply.byteLength);
        return s.owner.floatArray([0, 4, 8, 12].map(offset => view.getFloat32(offset, true)));
      }
      const a = s.attributesState.get(index) || {};
      const values = { 0x8622: s.enabledAttributes.has(index), 0x8623: a.size ?? 4, 0x8624: a.stride ?? 0, 0x8625: a.type ?? 0x1406, 0x886a: a.normalized ?? false, 0x889f: a.buffer || null };
      if (Object.hasOwn(values, pname)) return values[pname];
      error(s, INVALID_ENUM); return null;
    }
    getVertexAttribOffset(index, pname) {
      const s = context(this); if (!alive(s) || !indexValid(s, index)) return 0;
      if (pname !== 0x8645) { error(s, INVALID_ENUM); return 0; }
      return s.attributesState.get(index)?.offset || 0;
    }
    drawArrays(mode, first, count) {
      const s = context(this); if (!alive(s)) return;
      mode >>>= 0; first |= 0; count |= 0;
      if (mode < 0 || mode > 6) { error(s, INVALID_ENUM); return; }
      if (first < 0 || count < 0) { error(s, INVALID_VALUE); return; }
      if (!s.program) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(23, [mode, first, count]))?.ok) damage(s);
    }
    drawElements(mode, count, type, offset) {
      const s = context(this); if (!alive(s)) return;
      mode >>>= 0; count |= 0; type >>>= 0;
      offset = Math.trunc(Number(offset));
      if (!Number.isFinite(offset)) offset = 0;
      if (mode < 0 || mode > 6 || (type !== 0x1401 && type !== 0x1403 && !(type === 0x1405 && (s.version === 2 || extensionEnabled(s, 'OES_element_index_uint'))))) { error(s, INVALID_ENUM); return; }
      if (count < 0 || offset < 0) { error(s, INVALID_VALUE); return; }
      if ((type === 0x1403 && offset % 2) || (type === 0x1405 && offset % 4)) { error(s, INVALID_OPERATION); return; }
      const b = resource(s, s.elementBuffer, 'Buffer'); if (!b || !s.program) { error(s, INVALID_OPERATION); return; }
      if (count && offset + count * (type === 0x1401 ? 1 : type === 0x1403 ? 2 : 4) > (b.size || 0)) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(32, [b.id, mode, count, type, offset]))?.ok) damage(s);
    }
    clearColor(r, g, b, a) { invoke(context(this), command(69, [r, g, b, a].map(value => Math.min(1, Math.max(0, Number(value) || 0))), true)); }
    clearDepth(value) { invoke(context(this), command(71, [Math.min(1, Math.max(0, Number(value) || 0))], true)); }
    clearStencil(value) {
      const s = context(this);
      if (arguments.length < 1) throw new TypeError('Missing stencil clear value');
      value |= 0;
      invoke(s, command(87, [value]));
    }
    stencilFunc(func, reference, mask) {
      const s = context(this);
      if (arguments.length < 3) throw new TypeError('Missing stencil function arguments');
      func >>>= 0; reference |= 0; mask >>>= 0;
      invoke(s, command(88, [0x0408, func, reference, mask]));
    }
    stencilFuncSeparate(face, func, reference, mask) {
      const s = context(this);
      if (arguments.length < 4) throw new TypeError('Missing separate stencil function arguments');
      face >>>= 0; func >>>= 0; reference |= 0; mask >>>= 0;
      invoke(s, command(88, [face, func, reference, mask]));
    }
    stencilMask(mask) {
      const s = context(this);
      if (arguments.length < 1) throw new TypeError('Missing stencil mask');
      mask >>>= 0;
      invoke(s, command(89, [0x0408, mask]));
    }
    stencilMaskSeparate(face, mask) {
      const s = context(this);
      if (arguments.length < 2) throw new TypeError('Missing separate stencil mask arguments');
      face >>>= 0; mask >>>= 0;
      invoke(s, command(89, [face, mask]));
    }
    stencilOp(stencilFail, depthFail, depthPass) {
      const s = context(this);
      if (arguments.length < 3) throw new TypeError('Missing stencil operation arguments');
      stencilFail >>>= 0; depthFail >>>= 0; depthPass >>>= 0;
      invoke(s, command(90, [0x0408, stencilFail, depthFail, depthPass]));
    }
    stencilOpSeparate(face, stencilFail, depthFail, depthPass) {
      const s = context(this);
      if (arguments.length < 4) throw new TypeError('Missing separate stencil operation arguments');
      face >>>= 0; stencilFail >>>= 0; depthFail >>>= 0; depthPass >>>= 0;
      invoke(s, command(90, [face, stencilFail, depthFail, depthPass]));
    }
    clear(mask) {
      const s = context(this); if (!alive(s)) return;
      if ((mask >>> 0) & ~(0x4000 | 0x0100 | 0x0400)) { error(s, INVALID_VALUE); return; }
      if (invoke(s, command(70, [mask]))?.ok) damage(s);
    }
    viewport(x, y, width, height) { rectangle(this, 33, x, y, width, height); }
    scissor(x, y, width, height) { rectangle(this, 53, x, y, width, height); }
    enable(capability) { enable(this, capability, true, arguments.length); }
    disable(capability) { enable(this, capability, false, arguments.length); }
    isEnabled(capability) {
      const s = context(this);
      if (arguments.length < 1) throw new TypeError('Missing capability');
      capability >>>= 0;
      if (!alive(s)) return false;
      if (!capabilityValid(capability)) { error(s, INVALID_ENUM); return false; }
      return !!parameter(s, capability);
    }
    depthFunc(value) { const s = context(this); if (value < 0x0200 || value > 0x0207) { error(s, INVALID_ENUM); return; } invoke(s, command(45, [value])); }
    depthMask(value) { invoke(context(this), command(46, [!!value])); }
    colorMask(r, g, b, a) { invoke(context(this), command(54, [!!r, !!g, !!b, !!a])); }
    cullFace(value) { const s = context(this); if (![0x0404, 0x0405, 0x0408].includes(value)) { error(s, INVALID_ENUM); return; } invoke(s, command(56, [value])); }
    frontFace(value) { const s = context(this); if (![0x0900, 0x0901].includes(value)) { error(s, INVALID_ENUM); return; } invoke(s, command(57, [value])); }
    blendColor(r, g, b, a) { invoke(context(this), command(51, [r, g, b, a].map(value => Math.min(1, Math.max(0, Number(value) || 0))), true)); }
    blendFunc(source, destination) { this.blendFuncSeparate(source, destination, source, destination); }
    blendFuncSeparate(sr, dr, sa, da) {
      sr >>>= 0; dr >>>= 0; sa >>>= 0; da >>>= 0;
      const s = context(this), allowed = [0, 1, 0x0300, 0x0301, 0x0302, 0x0303, 0x0304, 0x0305, 0x0306, 0x0307, 0x0308, 0x8001, 0x8002, 0x8003, 0x8004];
      if (![sr, dr, sa, da].every(x => allowed.includes(x)) || dr === 0x0308 || da === 0x0308) { error(s, INVALID_ENUM); return; }
      if ([sr, dr].some(x => x === 0x8001 || x === 0x8002) && [sr, dr].some(x => x === 0x8003 || x === 0x8004)) { error(s, INVALID_OPERATION); return; }
      invoke(s, command(49, [sr, dr, sa, da]));
    }
    blendEquation(value) { this.blendEquationSeparate(value, value); }
    blendEquationSeparate(rgb, alpha) {
      const s = context(this); if (![rgb, alpha].every(x => [0x8006, 0x800a, 0x800b].includes(x))) { error(s, INVALID_ENUM); return; }
      invoke(s, command(50, [rgb, alpha]));
    }
    pixelStorei(pname, value) {
      const s = context(this); if (!alive(s)) return;
      if (pname === 0x9240) s.unpackFlip = !!value;
      else if (pname === 0x9241) s.unpackPremultiply = !!value;
      else if (pname === 0x9243 && [0, 0x9244].includes(value)) s.unpackColorSpace = value;
      else if ([0x0d05, 0x0cf5].includes(pname) && [1, 2, 4, 8].includes(value)) s[pname === 0x0d05 ? 'packAlignment' : 'unpackAlignment'] = value;
      else error(s, [0x9243, 0x0d05, 0x0cf5].includes(pname) ? INVALID_VALUE : INVALID_ENUM);
    }
    createTexture() { return create(this, 'Texture', 24); }
    activeTexture(value) {
      const s = context(this); if (!alive(s)) return;
      if (!Number.isInteger(value) || value < 0x84c0 || value >= 0x84c0 + s.maxTextureUnits) { error(s, INVALID_ENUM); return; }
      s.activeTexture = value - 0x84c0;
    }
    bindTexture(target, texture) {
      const s = context(this); if (!alive(s)) return;
      if (target !== 0x0de1) { error(s, INVALID_ENUM); return; }
      const t = resource(s, texture, 'Texture', true); if (t === undefined) return;
      if (invoke(s, command(25, [s.activeTexture, t?.id || 0]))?.ok) { s.textures.set(s.activeTexture, texture); if (t) t.bound = true; }
    }
    texParameteri(target, pname, value) {
      const s = context(this); if (!alive(s)) return;
      if (target !== 0x0de1 || (![0x2800, 0x2801, 0x2802, 0x2803].includes(pname) && !(pname === 0x84fe && extensionEnabled(s, 'EXT_texture_filter_anisotropic')))) { error(s, INVALID_ENUM); return; }
      const t = resource(s, s.textures.get(s.activeTexture), 'Texture'); if (!t) return;
      if (invoke(s, command(27, [s.activeTexture, pname, value]))?.ok) (t.parameters ||= new Map()).set(pname, value);
    }
    texParameterf(target, pname, value) { this.texParameteri(target, pname, value | 0); }
    getTexParameter(target, pname) {
      const s = context(this); if (!alive(s)) return null;
      if (target !== 0x0de1 || (![0x2800, 0x2801, 0x2802, 0x2803].includes(pname) && !(pname === 0x84fe && extensionEnabled(s, 'EXT_texture_filter_anisotropic')))) { error(s, INVALID_ENUM); return null; }
      const t = resource(s, s.textures.get(s.activeTexture), 'Texture'); if (!t) return null;
      return t.parameters?.get(pname) ?? ({ 0x2800: 0x2601, 0x2801: 0x2702, 0x2802: 0x2901, 0x2803: 0x2901, 0x84fe: 1 })[pname];
    }
    texImage2D(target, level, internalFormat, format, type, source) {
      textureUpload(this, false, Array.from(arguments));
    }
    texSubImage2D(target, level, x, y, format, type, source) { textureUpload(this, true, Array.from(arguments)); }
    compressedTexImage2D(target, level, internalformat, width, height, border, data) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; level |= 0; internalformat >>>= 0; width |= 0; height |= 0;
      const formats = Object.keys(COMPRESSED_FORMATS).filter(name => extensionEnabled(s, name)).flatMap(name => COMPRESSED_FORMATS[name]);
      if (target !== 0x0de1 || !formats.includes(internalformat)) { error(s, INVALID_ENUM); return; }
      if (level < 0 || level > 16 || (border | 0) !== 0 || width < 0 || height < 0 || width > 4096 || height > 4096) { error(s, INVALID_VALUE); return; }
      const t = resource(s, s.textures.get(s.activeTexture), 'Texture'); if (!t) return;
      const bytesData = viewBytes(data); if (!bytesData) throw new TypeError('Expected an ArrayBufferView');
      if (bytesData.length > 131072) { error(s, OUT_OF_MEMORY); return; }
      if (invoke(s, append([command(99, [s.activeTexture, level, internalformat, width, height, bytesData.length]), bytesData]))?.ok && level === 0) assignRecord(t, { width, height });
    }
    compressedTexSubImage2D(target, level, x, y, width, height, format, data) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; level |= 0; x |= 0; y |= 0; width |= 0; height |= 0; format >>>= 0;
      const formats = Object.keys(COMPRESSED_FORMATS).filter(name => extensionEnabled(s, name)).flatMap(name => COMPRESSED_FORMATS[name]);
      if (target !== 0x0de1 || !formats.includes(format)) { error(s, INVALID_ENUM); return; }
      if (level < 0 || level > 16 || x < 0 || y < 0 || width < 0 || height < 0) { error(s, INVALID_VALUE); return; }
      const t = resource(s, s.textures.get(s.activeTexture), 'Texture'); if (!t) return;
      const bytesData = viewBytes(data); if (!bytesData) throw new TypeError('Expected an ArrayBufferView');
      if (bytesData.length > 131072) { error(s, OUT_OF_MEMORY); return; }
      invoke(s, append([command(100, [s.activeTexture, level, x, y, width, height, format, bytesData.length]), bytesData]));
    }
    generateMipmap(target) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (target !== 0x0de1) { error(s, INVALID_ENUM); return; }
      if (!resource(s, s.textures.get(s.activeTexture), 'Texture')) return;
      invoke(s, command(75, [s.activeTexture]));
    }
    deleteTexture(texture) {
      const s = context(this);
      if (!remove(this, texture, 'Texture', 28)) return;
      for (const [unit, bound] of s.textures) if (bound === texture) s.textures.set(unit, null);
      const framebuffer = objectData(s.framebuffer);
      if (framebuffer?.colorAttachment === texture) framebuffer.colorAttachment = null;
    }
    isTexture(texture) { return isResource(this, texture, 'Texture'); }
    createFramebuffer() { return create(this, 'Framebuffer', 35); }
    bindFramebuffer(target, framebuffer) {
      const s = context(this); if (!alive(s)) return;
      if (target !== 0x8d40) { error(s, INVALID_ENUM); return; }
      const f = resource(s, framebuffer, 'Framebuffer', true); if (f === undefined) return;
      if (invoke(s, command(36, [f?.id || 0]))?.ok) { s.framebuffer = framebuffer; if (f) f.bound = true; }
    }
    framebufferTexture2D(target, attachment, textarget, texture, level) {
      const s = context(this); if (!alive(s)) return;
      if (target !== 0x8d40 || attachment !== 0x8ce0 || textarget !== 0x0de1) { error(s, INVALID_ENUM); return; }
      if (level !== 0) { error(s, INVALID_VALUE); return; }
      if (!s.framebuffer) { error(s, INVALID_OPERATION); return; }
      const t = resource(s, texture, 'Texture', true); if (t === undefined) return;
      if (invoke(s, command(37, [t?.id || 0]))?.ok) objectData(s.framebuffer).colorAttachment = texture;
    }
    checkFramebufferStatus(target) { const s = context(this); if (target !== 0x8d40) { error(s, INVALID_ENUM); return 0; } return intReply(s, command(38)); }
    getFramebufferAttachmentParameter(target, attachment, pname) {
      const s = context(this);
      if (arguments.length < 3) throw new TypeError('Missing framebuffer attachment query arguments');
      target >>>= 0; attachment >>>= 0; pname >>>= 0;
      if (!alive(s)) return null;
      if (target !== 0x8d40) { error(s, INVALID_ENUM); return null; }
      const response = invoke(s, command(80, [attachment, pname]));
      const reply = response?.replies[0];
      if (!response?.ok || reply?.length !== 4) return null;
      const value = new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true);
      if (pname !== 0x8cd1) return value;
      if (!value) return null;
      const framebuffer = objectData(s.framebuffer);
      const object = framebuffer?.[attachmentProperty(attachment)];
      return objectData(object)?.id === value ? object : null;
    }
    deleteFramebuffer(framebuffer) {
      const s = context(this);
      if (!remove(this, framebuffer, 'Framebuffer', 39)) return;
      const data = objectData(framebuffer);
      data.colorAttachment = null; data.depthAttachment = null;
      for (let i = 1; i < 8; i++) data['colorAttachment' + i] = null;
      data.stencilAttachment = null; data.depthStencilAttachment = null;
      if (s.framebuffer === framebuffer) s.framebuffer = null;
    }
    isFramebuffer(framebuffer) { return isResource(this, framebuffer, 'Framebuffer'); }
    createRenderbuffer() { return create(this, 'Renderbuffer', 40); }
    bindRenderbuffer(target, renderbuffer) {
      const s = context(this); if (!alive(s)) return;
      if (target !== 0x8d41) { error(s, INVALID_ENUM); return; }
      const r = resource(s, renderbuffer, 'Renderbuffer', true); if (r !== undefined) { s.renderbuffer = renderbuffer; if (r) r.bound = true; }
    }
    getRenderbufferParameter(target, pname) {
      const s = context(this);
      if (arguments.length < 2) throw new TypeError('Missing renderbuffer query arguments');
      target >>>= 0; pname >>>= 0;
      if (!alive(s)) return null;
      if (target !== 0x8d41) { error(s, INVALID_ENUM); return null; }
      const renderbuffer = resource(s, s.renderbuffer, 'Renderbuffer'); if (!renderbuffer) return null;
      const response = invoke(s, command(82, [renderbuffer.id, pname]));
      const reply = response?.replies[0];
      return response?.ok && reply?.length === 4
        ? new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true) : null;
    }
    renderbufferStorage(target, format, width, height) {
      const s = context(this);
      if (arguments.length < 4) throw new TypeError('Missing renderbuffer storage arguments');
      target >>>= 0; format >>>= 0; width |= 0; height |= 0;
      if (!alive(s)) return;
      if (target !== 0x8d41 || ![0x81a5, 0x8056, 0x8d62, 0x8057, 0x8d48, 0x84f9].includes(format)
        && !(s.version === 2 && [0x8058, 0x8051, 0x8229, 0x822b, 0x8c43, 0x881a, 0x8814, 0x822d, 0x822f, 0x822e, 0x8230, 0x81a6, 0x8cac, 0x88f0, 0x8cad].includes(format))) { error(s, INVALID_ENUM); return; }
      if (width < 0 || height < 0 || width > 4096 || height > 4096) { error(s, INVALID_VALUE); return; }
      if (width * height * 4 > 8388608) { error(s, OUT_OF_MEMORY); return; }
      const r = resource(s, s.renderbuffer, 'Renderbuffer'); if (!r) return;
      if (invoke(s, command(84, [r.id, format, width, height]))?.ok) assignRecord(r, { width, height, format });
    }
    framebufferRenderbuffer(target, attachment, renderbufferTarget, renderbuffer) {
      const s = context(this);
      if (arguments.length < 4) throw new TypeError('Missing framebuffer renderbuffer arguments');
      target >>>= 0; attachment >>>= 0; renderbufferTarget >>>= 0;
      if (renderbuffer != null && objectData(renderbuffer)?.kind !== 'Renderbuffer') throw new TypeError('Expected WebGLRenderbuffer');
      if (!alive(s)) return;
      const property = attachmentProperty(attachment);
      if (target !== 0x8d40 || !property || renderbufferTarget !== 0x8d41) { error(s, INVALID_ENUM); return; }
      if (!s.framebuffer) { error(s, INVALID_OPERATION); return; }
      const r = resource(s, renderbuffer, 'Renderbuffer', true); if (r === undefined) return;
      if (invoke(s, command(85, [attachment, r?.id || 0]))?.ok)
        objectData(s.framebuffer)[property] = renderbuffer ?? null;
    }
    deleteRenderbuffer(renderbuffer) {
      const s = context(this);
      if (!remove(this, renderbuffer, 'Renderbuffer', 43)) return;
      if (s.renderbuffer === renderbuffer) s.renderbuffer = null;
      const framebuffer = objectData(s.framebuffer);
      if (framebuffer?.colorAttachment === renderbuffer) framebuffer.colorAttachment = null;
      if (framebuffer?.depthAttachment === renderbuffer) framebuffer.depthAttachment = null;
      if (framebuffer?.stencilAttachment === renderbuffer) framebuffer.stencilAttachment = null;
      if (framebuffer?.depthStencilAttachment === renderbuffer) framebuffer.depthStencilAttachment = null;
    }
    isRenderbuffer(renderbuffer) { return isResource(this, renderbuffer, 'Renderbuffer'); }
    readPixels(x, y, width, height, format, type, pixels) {
      const s = context(this);
      if (arguments.length < 7) throw new TypeError('Missing pixel readback arguments');
      if (pixels != null && !isArrayBufferView(pixels)) throw new TypeError('Expected an ArrayBufferView');
      if (!alive(s)) return;
      if (format !== 0x1908 || type !== 0x1401) { error(s, INVALID_ENUM); return; }
      if (pixels == null || width < 0 || height < 0 || !Number.isInteger(width) || !Number.isInteger(height)) { error(s, INVALID_VALUE); return; }
      const kind = typedArrayKind(pixels);
      if (kind !== 'Uint8Array' && kind !== 'Uint8ClampedArray') { error(s, INVALID_OPERATION); return; }
      const row = width * 4, stride = Math.ceil(row / s.packAlignment) * s.packAlignment;
      const length = byteLength(pixels);
      if (length < (height ? stride * (height - 1) + row : 0)) { error(s, INVALID_OPERATION); return; }
      if (width > 4096 || height > 4096) { error(s, INVALID_VALUE); return; }
      const source = query(s, command(74, [x | 0, y | 0, width, height]));
      if (!source || byteLength(source) !== width * height * 4) return;
      const destination = new BufferBytes(byteBuffer(pixels), byteOffset(pixels), length);
      for (let rowIndex = 0; rowIndex < height; rowIndex++) {
        const slice = new BufferBytes(byteBuffer(source), byteOffset(source) + rowIndex * row, row);
        setBytes(destination, slice, rowIndex * stride);
      }
    }
    flush() { const s = context(this); if (alive(s)) query(s, command(59)); }
    finish() { const s = context(this); if (alive(s)) query(s, command(59)); }
    _resizeFromCanvas() {
      const s = context(this); if (s.lost) return;
      try { if (!ops.op_native_webgl_resize(canvasNid(s.canvas), s.frameId)) lose(s); } catch (_) { lose(s); }
      damage(s);
    }
    _snapshotForCanvas() {
      const s = context(this); if (!alive(s)) return null;
      const source = query(s, command(59)); if (!source?.length) return null;
      const width = Math.max(1, s.canvas.width), height = Math.max(1, s.canvas.height), stride = width * 4;
      const data = bytes(source.length);
      for (let row = 0; row < height; row++) data.set(source.subarray(row * stride, (row + 1) * stride), (height - 1 - row) * stride);
      if (s.attributes.premultipliedAlpha) for (let offset = 0; offset < data.length; offset += 4) {
        const alpha = data[offset + 3];
        for (let channel = 0; channel < 3; channel++) data[offset + channel] = alpha ? Math.min(255, Math.round(data[offset + channel] * 255 / alpha)) : 0;
      }
      return { _w: s.canvas.width, _h: s.canvas.height, _buf: data };
    }
  }
  function isResource(gl, object, kind) { const s = context(gl), data = objectData(object); return alive(s) && !!data && data.context === s && data.kind === kind && (!data.deleted || retained(data)) && (!['Buffer', 'Texture', 'Framebuffer', 'Renderbuffer'].includes(kind) || !!data.bound); }
  function infoLog(gl, object, kind, op) {
    const s = context(gl); if (!alive(s)) return null;
    const r = resource(s, object, kind, false, true); if (!r) return null;
    const reply = query(s, command(op, [r.id])); if (reply?.length !== 4104) return null;
    const length = new DataView(reply.buffer, reply.byteOffset, reply.byteLength).getUint32(4, true);
    return decoder.decode(reply.subarray(8, 8 + length));
  }
  function locationQuery(gl, program, name, op) {
    const s = context(gl); if (!alive(s)) return -1;
    const p = resource(s, program, 'Program'); name = String(name);
    if (!p || !nameValid(s, name)) return -1;
    if (name.startsWith('gl_')) return -1;
    return intReply(s, named(op, p.id, name), -1);
  }
  function activeInfo(gl, program, index, uniform) {
    const s = context(gl); if (!alive(s)) return null;
    const p = resource(s, program, 'Program'); if (!p) return null;
    if (index < 0 || !Number.isInteger(index)) { error(s, INVALID_VALUE); return null; }
    const reply = query(s, command(66, [p.id, index, +uniform])); if (reply?.length !== 268) return null;
    const view = new DataView(reply.buffer, reply.byteOffset, reply.byteLength), length = view.getUint32(8, true);
    return s.owner.activeInfo(view.getInt32(0, true), view.getUint32(4, true), decoder.decode(reply.subarray(12, 12 + length)));
  }
  function attributeEnable(gl, index, enabled, argumentCount) {
    const s = context(gl);
    if (argumentCount < 1) throw new TypeError('Missing vertex attribute index');
    index >>>= 0;
    if (!alive(s) || !indexValid(s, index)) return;
    if (invoke(s, command(22, [index, +enabled]))?.ok) { if (enabled) s.enabledAttributes.add(index); else s.enabledAttributes.delete(index); }
  }
  function rectangle(gl, op, x, y, width, height) {
    const s = context(gl); if (!alive(s)) return;
    if (width < 0 || height < 0 || width > 0x7fffffff || height > 0x7fffffff) { error(s, INVALID_VALUE); return; }
    invoke(s, command(op, [x | 0, y | 0, width, height]));
  }
  function capabilityValid(capability) {
    switch (capability) {
      case 0x0b71: case 0x0be2: case 0x0c11: case 0x0b44: case 0x0b90:
      case 0x0bd0: case 0x8037: case 0x809e: case 0x80a0: return true;
      default: return false;
    }
  }
  function enable(gl, capability, enabled, argumentCount) {
    const s = context(gl);
    if (argumentCount < 1) throw new TypeError('Missing capability');
    capability >>>= 0;
    if (!alive(s)) return;
    if (!capabilityValid(capability)) { error(s, INVALID_ENUM); return; }
    invoke(s, command(86, [capability, +enabled]));
  }
  function attachmentProperty(attachment) {
    if (attachment >= 0x8ce0 && attachment <= 0x8ce7)
      return attachment === 0x8ce0 ? 'colorAttachment' : 'colorAttachment' + (attachment - 0x8ce0);
    switch (attachment) {
      case 0x8d00: return 'depthAttachment';
      case 0x8d20: return 'stencilAttachment';
      case 0x821a: return 'depthStencilAttachment';
      default: return null;
    }
  }
  function imagePixels(s, image) {
    if (!(image instanceof HTMLImageElement) || _cache.get(image._nid) !== image) {
      throw new TypeError('Expected an HTMLImageElement from this document');
    }
    if (_nodeDocumentOf(image) !== globalThis.document) { error(s, INVALID_OPERATION); return null; }
    const result = ops.op_native_webgl_image_pixels(image._nid, _realmFrameId);
    if (!result || result.length < 8) { error(s, INVALID_VALUE); return null; }
    const header = new DataView(result.buffer, result.byteOffset, result.byteLength);
    const width = header.getUint32(0, true), height = header.getUint32(4, true);
    if (width === 0xffffffff) {
      if (height === 1) throw new DOMException('The image is not origin-clean.', 'SecurityError');
      error(s, height === 3 ? OUT_OF_MEMORY : INVALID_VALUE); return null;
    }
    if (width > 4096 || height > 4096 || width * height * 4 > 8388608 || result.length !== 8 + width * height * 4) {
      error(s, OUT_OF_MEMORY); return null;
    }
    return { width, height, data: result.subarray(8) };
  }
  class WebGL2RenderingContext extends WebGLRenderingContext {
    createVertexArray() { return create(this, 'VertexArrayObject', 94); }
    bindVertexArray(vao) {
      const s = context(this); if (!alive(s)) return;
      const d = resource(s, vao, 'VertexArrayObject', true); if (d === undefined) return;
      if (invoke(s, command(95, [d?.id || 0]))?.ok) s.vertexArray = vao;
    }
    deleteVertexArray(vao) {
      const s = context(this);
      if (remove(this, vao, 'VertexArrayObject', 96) && s.vertexArray === vao) s.vertexArray = null;
    }
    isVertexArray(vao) {
      const s = context(this); if (!alive(s)) return false;
      const d = resource(s, vao, 'VertexArrayObject', false, true);
      if (!d || d.deleted) return false;
      return !!intReply(s, command(97, [d.id]));
    }
    drawArraysInstanced(mode, first, count, instances) {
      const s = context(this); if (!alive(s)) return;
      mode >>>= 0; first |= 0; count |= 0; instances |= 0;
      if (mode > 6) { error(s, INVALID_ENUM); return; }
      if (first < 0 || count < 0 || instances < 0) { error(s, INVALID_VALUE); return; }
      if (!s.program) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(91, [mode, first, count, instances]))?.ok) damage(s);
    }
    drawElementsInstanced(mode, count, type, offset, instances) {
      const s = context(this); if (!alive(s)) return;
      mode >>>= 0; count |= 0; type >>>= 0; instances |= 0;
      offset = Math.trunc(Number(offset)); if (!Number.isFinite(offset)) offset = 0;
      if (mode > 6 || (type !== 0x1401 && type !== 0x1403 && type !== 0x1405)) { error(s, INVALID_ENUM); return; }
      if (count < 0 || offset < 0 || instances < 0) { error(s, INVALID_VALUE); return; }
      const b = resource(s, s.elementBuffer, 'Buffer'); if (!b || !s.program) { error(s, INVALID_OPERATION); return; }
      const size = type === 0x1401 ? 1 : type === 0x1403 ? 2 : 4;
      if (offset % size) { error(s, INVALID_OPERATION); return; }
      if (count && offset + count * size > (b.size || 0)) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(92, [b.id, mode, count, type, offset, instances]))?.ok) damage(s);
    }
    vertexAttribDivisor(index, divisor) {
      const s = context(this); if (!alive(s)) return;
      index >>>= 0; divisor >>>= 0;
      if (!indexValid(s, index)) return;
      if (invoke(s, command(93, [index, divisor]))?.ok) {
        const state = s.attributesState.get(index) || {};
        state.divisor = divisor;
        s.attributesState.set(index, state);
      }
    }
    vertexAttribIPointer(index, size, type, stride, offset) {
      const s = context(this);
      if (arguments.length < 5) throw new TypeError('Missing vertex attribute pointer arguments');
      index >>>= 0; size |= 0; type >>>= 0; stride |= 0;
      offset = Math.trunc(Number(offset)); if (!Number.isFinite(offset)) offset = 0;
      if (!alive(s) || !indexValid(s, index)) return;
      const elementSize = type === 0x1404 || type === 0x1405 ? 4 : type === 0x1402 || type === 0x1403 ? 2
        : type === 0x1400 || type === 0x1401 ? 1 : 0;
      if (!elementSize) { error(s, INVALID_ENUM); return; }
      if (size < 1 || size > 4 || stride < 0 || stride > 255 || offset < 0) { error(s, INVALID_VALUE); return; }
      if (offset > 0x7fffffff || !s.arrayBuffer && offset !== 0) { error(s, INVALID_OPERATION); return; }
      if (stride % elementSize || offset % elementSize) { error(s, INVALID_OPERATION); return; }
      const b = resource(s, s.arrayBuffer, 'Buffer', true); if (b === undefined) return;
      if (invoke(s, command(104, [index, b?.id || 0, size, type, stride, offset]))?.ok)
        s.attributesState.set(index, { buffer: s.arrayBuffer || null, size, type, normalized: false, stride, offset, integer: true });
    }
    getVertexAttrib(index, pname) {
      const s = context(this);
      index >>>= 0; pname >>>= 0;
      if (pname === 0x88fd || pname === 0x88fe) {
        if (!alive(s) || !indexValid(s, index)) return null;
        const state = s.attributesState.get(index);
        return pname === 0x88fd ? !!state?.integer : (state?.divisor || 0);
      }
      return super.getVertexAttrib(index, pname);
    }
    drawBuffers(buffers) {
      const s = context(this); if (!alive(s)) return;
      const values = Array.from(buffers, value => value >>> 0);
      if (!values.length || values.length > 16 || values.some(value => !(value === 0 || value === 0x0404 || value === 0x0405 || (value >= 0x8ce0 && value <= 0x8cef)))) { error(s, INVALID_ENUM); return; }
      if (invoke(s, command(98, [values.length, ...values]))?.ok) s.drawBuffers = values;
    }
    readBuffer(src) {
      const s = context(this); if (!alive(s)) return;
      src >>>= 0;
      if (!(src === 0 || src === 0x0404 || src === 0x0405 || (src >= 0x8ce0 && src <= 0x8cef))) { error(s, INVALID_ENUM); return; }
      if (invoke(s, command(105, [src]))?.ok) s.readBuffer = src;
    }
    blitFramebuffer(srcX0, srcY0, srcX1, srcY1, dstX0, dstY0, dstX1, dstY1, mask, filter) {
      const s = context(this); if (!alive(s)) return;
      mask >>>= 0; filter >>>= 0;
      if (mask & ~0x4500 || (filter !== 0x2600 && filter !== 0x2601)) { error(s, INVALID_ENUM); return; }
      const words = [srcX0, srcY0, srcX1, srcY1, dstX0, dstY0, dstX1, dstY1].map(value => Math.trunc(Number(value)) || 0);
      if (invoke(s, command(102, [...words, mask, filter]))?.ok) damage(s);
    }
    bindFramebuffer(target, framebuffer) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (target === 0x8d40) {
        super.bindFramebuffer(target, framebuffer);
        s.readFramebuffer = framebuffer;
        return;
      }
      if (target !== 0x8ca8 && target !== 0x8ca9) { error(s, INVALID_ENUM); return; }
      const f = resource(s, framebuffer, 'Framebuffer', true); if (f === undefined) return;
      if (invoke(s, command(106, [target, f?.id || 0]))?.ok) {
        if (target === 0x8ca8) s.readFramebuffer = framebuffer;
        else s.framebuffer = framebuffer;
        if (f) f.bound = true;
      }
    }
    _withReadFramebufferAsDraw(fn) {
      const s = context(this);
      const readId = objectData(s.readFramebuffer)?.id || 0;
      const drawId = objectData(s.framebuffer)?.id || 0;
      if (readId === drawId) return fn();
      invoke(s, command(106, [0x8ca9, readId]));
      try { return fn(); } finally { invoke(s, command(106, [0x8ca9, drawId])); }
    }
    framebufferTexture2D(target, attachment, textarget, texture, level) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; attachment >>>= 0; textarget >>>= 0; level |= 0;
      const maxAttachments = parameter(s, 0x8cdf) || 1;
      if (attachment < 0x8ce0 || attachment >= 0x8ce0 + maxAttachments
        || (textarget !== 0x0de1 && (textarget < 0x8515 || textarget > 0x851a))) { error(s, INVALID_ENUM); return; }
      if (level < 0) { error(s, INVALID_VALUE); return; }
      const t = resource(s, texture, 'Texture', true); if (t === undefined) return;
      const attach = () => {
        if (invoke(s, command(144, [attachment, textarget, t?.id || 0, level]))?.ok)
          objectData(target === 0x8ca8 ? s.readFramebuffer : s.framebuffer)[attachmentProperty(attachment)] = texture;
      };
      if (target === 0x8d40 || target === 0x8ca9) {
        if (!s.framebuffer) { error(s, INVALID_OPERATION); return; }
        attach();
      } else if (target === 0x8ca8) {
        if (!s.readFramebuffer) { error(s, INVALID_OPERATION); return; }
        this._withReadFramebufferAsDraw(attach);
      } else error(s, INVALID_ENUM);
    }
    framebufferTextureLayer(target, attachment, texture, level, layer) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; attachment >>>= 0; level |= 0; layer |= 0;
      const maxAttachments = parameter(s, 0x8cdf) || 1;
      if (attachment < 0x8ce0 || attachment >= 0x8ce0 + maxAttachments) { error(s, INVALID_ENUM); return; }
      if (level < 0 || layer < 0) { error(s, INVALID_VALUE); return; }
      const t = resource(s, texture, 'Texture', true); if (t === undefined) return;
      const attach = () => {
        if (invoke(s, command(145, [attachment, t?.id || 0, level, layer]))?.ok)
          objectData(target === 0x8ca8 ? s.readFramebuffer : s.framebuffer)[attachmentProperty(attachment)] = texture;
      };
      if (target === 0x8d40 || target === 0x8ca9) {
        if (!s.framebuffer) { error(s, INVALID_OPERATION); return; }
        attach();
      } else if (target === 0x8ca8) {
        if (!s.readFramebuffer) { error(s, INVALID_OPERATION); return; }
        this._withReadFramebufferAsDraw(attach);
      } else error(s, INVALID_ENUM);
    }
    framebufferRenderbuffer(target, attachment, renderbufferTarget, renderbuffer) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (target === 0x8d40 || target === 0x8ca9) { super.framebufferRenderbuffer(0x8d40, attachment, renderbufferTarget, renderbuffer); return; }
      if (target !== 0x8ca8) { error(s, INVALID_ENUM); return; }
      attachment >>>= 0; renderbufferTarget >>>= 0;
      const property = attachmentProperty(attachment);
      if (!property || renderbufferTarget !== 0x8d41) { error(s, INVALID_ENUM); return; }
      if (!s.readFramebuffer) { error(s, INVALID_OPERATION); return; }
      const r = resource(s, renderbuffer, 'Renderbuffer', true); if (r === undefined) return;
      this._withReadFramebufferAsDraw(() => {
        if (invoke(s, command(85, [attachment, r?.id || 0]))?.ok)
          objectData(s.readFramebuffer)[property] = renderbuffer ?? null;
      });
    }
    checkFramebufferStatus(target) {
      const s = context(this); target >>>= 0;
      if (target === 0x8d40 || target === 0x8ca9) return super.checkFramebufferStatus(0x8d40);
      if (target !== 0x8ca8) { error(s, INVALID_ENUM); return 0; }
      return this._withReadFramebufferAsDraw(() => intReply(s, command(38)));
    }
    getFramebufferAttachmentParameter(target, attachment, pname) {
      const s = context(this); target >>>= 0;
      if (target === 0x8d40 || target === 0x8ca9) return super.getFramebufferAttachmentParameter(0x8d40, attachment, pname);
      if (target !== 0x8ca8) { error(s, INVALID_ENUM); return null; }
      attachment >>>= 0; pname >>>= 0;
      if (!alive(s)) return null;
      return this._withReadFramebufferAsDraw(() => {
        const response = invoke(s, command(80, [attachment, pname]));
        const reply = response?.replies[0];
        if (!response?.ok || reply?.length !== 4) return null;
        const value = new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true);
        if (pname !== 0x8cd1) return value;
        if (!value) return null;
        const object = objectData(s.readFramebuffer)?.[attachmentProperty(attachment)];
        return objectData(object)?.id === value ? object : null;
      });
    }
    renderbufferStorageMultisample(target, samples, internalformat, width, height) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; samples |= 0; internalformat >>>= 0; width |= 0; height |= 0;
      const formats = [0x81a5, 0x8056, 0x8d62, 0x8057, 0x8d48, 0x8058, 0x8051, 0x8229, 0x822b, 0x8c43, 0x881a, 0x8814, 0x822d, 0x822f, 0x822e, 0x8230, 0x81a6, 0x8cac, 0x88f0, 0x8cad];
      if (target !== 0x8d41 || !formats.includes(internalformat)) { error(s, INVALID_ENUM); return; }
      if (samples < 0 || width < 0 || height < 0 || width > 4096 || height > 4096) { error(s, INVALID_VALUE); return; }
      const r = resource(s, s.renderbuffer, 'Renderbuffer'); if (!r) return;
      if (invoke(s, command(103, [r.id, samples, internalformat, width, height]))?.ok)
        assignRecord(r, { width, height, format: internalformat, samples });
    }
    texStorage2D(target, levels, internalformat, width, height) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; levels |= 0; internalformat >>>= 0; width |= 0; height |= 0;
      const formats = [0x8058, 0x8051, 0x8229, 0x822b, 0x8c43, 0x8c41, 0x881a, 0x8814, 0x881b, 0x8815, 0x822d, 0x822e, 0x822f, 0x8230, 0x81a6, 0x8cac, 0x88f0, 0x8cad];
      if (target !== 0x0de1 || !formats.includes(internalformat)) { error(s, INVALID_ENUM); return; }
      const maxLevels = Math.floor(Math.log2(Math.max(width, height))) + 1;
      if (levels < 1 || levels > maxLevels || width < 1 || height < 1 || width > 4096 || height > 4096) { error(s, INVALID_VALUE); return; }
      const t = resource(s, s.textures.get(s.activeTexture), 'Texture'); if (!t) return;
      if (t.immutable) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(147, [s.activeTexture, levels, internalformat, width, height]))?.ok)
        assignRecord(t, { width, height, immutable: true });
    }
    _textureForTarget(target) {
      const s = context(this);
      if (target === 0x806f) return s.textures3d.get(s.activeTexture);
      if (target === 0x8c1a) return s.texturesArray.get(s.activeTexture);
      return s.textures.get(s.activeTexture);
    }
    bindTexture(target, texture) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (target === 0x0de1) { super.bindTexture(target, texture); return; }
      if (target !== 0x806f && target !== 0x8c1a) { error(s, INVALID_ENUM); return; }
      const t = resource(s, texture, 'Texture', true); if (t === undefined) return;
      if (t && t.target && t.target !== target) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(146, [s.activeTexture, target, t?.id || 0]))?.ok) {
        const map = target === 0x806f ? s.textures3d : s.texturesArray;
        if (texture) map.set(s.activeTexture, texture); else map.delete(s.activeTexture);
        if (t) { t.bound = true; t.target = target; }
      }
    }
    texStorage3D(target, levels, internalformat, width, height, depth) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; levels |= 0; internalformat >>>= 0; width |= 0; height |= 0; depth |= 0;
      const formats = [0x8058, 0x8051, 0x8229, 0x822b, 0x8c43, 0x8c41, 0x881a, 0x8814, 0x881b, 0x8815, 0x822d, 0x822e, 0x822f, 0x8230, 0x81a6, 0x8cac, 0x88f0, 0x8cad];
      if ((target !== 0x806f && target !== 0x8c1a) || !formats.includes(internalformat)) { error(s, INVALID_ENUM); return; }
      const maxLevels = Math.floor(Math.log2(Math.max(width, height, target === 0x806f ? depth : 1))) + 1;
      if (levels < 1 || levels > maxLevels || width < 1 || height < 1 || depth < 1 || width > 4096 || height > 4096 || depth > 2048) { error(s, INVALID_VALUE); return; }
      const t = resource(s, this._textureForTarget(target), 'Texture'); if (!t) return;
      if (t.immutable) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(148, [s.activeTexture, target, levels, internalformat, width, height, depth]))?.ok)
        assignRecord(t, { width, height, depth, immutable: true });
    }
    _texImage3D(sub, args) {
      const s = context(this); if (!alive(s)) return;
      const target = args[0] >>> 0, level = args[1] | 0;
      let internalformat, width, height, depth, format, type, source, x = 0, y = 0, z = 0;
      if (sub) {
        x = args[2] | 0; y = args[3] | 0; z = args[4] | 0;
        width = args[5] | 0; height = args[6] | 0; depth = args[7] | 0;
        format = args[8] >>> 0; type = args[9] >>> 0; source = args[10];
      } else {
        internalformat = args[2] >>> 0; width = args[3] | 0; height = args[4] | 0; depth = args[5] | 0;
        format = args[7] >>> 0; type = args[8] >>> 0; source = args[9];
      }
      if (target !== 0x806f && target !== 0x8c1a) { error(s, INVALID_ENUM); return; }
      const combos = { 0x1908: [0x1401, 0x1406, 0x140b], 0x1907: [0x1401], 0x1903: [0x1401, 0x1406], 0x8227: [0x1401, 0x1406], 0x1902: [0x1405, 0x1406], 0x84f9: [0x84fa] };
      if (!combos[format]?.includes(type)) { error(s, INVALID_ENUM); return; }
      if (!sub && ![0x8058, 0x8051, 0x8229, 0x822b, 0x8c43, 0x8c41, 0x881a, 0x8814, 0x881b, 0x8815, 0x822d, 0x822e, 0x822f, 0x8230, 0x81a6, 0x8cac, 0x88f0, 0x8cad, 0x1908, 0x1907, 0x1903, 0x8227].includes(internalformat)) { error(s, INVALID_ENUM); return; }
      if (level < 0 || level > 16 || width < 0 || height < 0 || depth < 0 || width > 4096 || height > 4096 || depth > 2048 || x < 0 || y < 0 || z < 0) { error(s, INVALID_VALUE); return; }
      const t = resource(s, this._textureForTarget(target), 'Texture'); if (!t) return;
      if (!sub && t.immutable) { error(s, INVALID_OPERATION); return; }
      const components = { 0x1908: 4, 0x1907: 3, 0x1903: 1, 0x8227: 2, 0x1902: 1, 0x84f9: 1 }[format];
      const typeSize = { 0x1401: 1, 0x140b: 2, 0x1406: 4, 0x1405: 4, 0x84fa: 4 }[type];
      const expected = width * height * depth * components * typeSize;
      let data = bytes(0);
      if (source != null) {
        const view = viewBytes(source);
        if (!view) throw new TypeError('Expected an ArrayBufferView or null');
        if (view.length !== expected) { error(s, INVALID_VALUE); return; }
        data = view;
      } else if (sub) { error(s, INVALID_VALUE); return; }
      if (data.length > 131072) { error(s, OUT_OF_MEMORY); return; }
      const payload = sub
        ? command(150, [s.activeTexture, target, level, x, y, z, width, height, depth, format, type, data.length])
        : command(149, [s.activeTexture, target, level, internalformat, width, height, depth, format, type, data.length]);
      if (invoke(s, append([payload, data]))?.ok && !sub && level === 0)
        assignRecord(t, { width, height, depth });
    }
    texImage3D(...args) { this._texImage3D(false, args); }
    texSubImage3D(...args) { this._texImage3D(true, args); }
    texParameteri(target, pname, value) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; pname >>>= 0;
      const v2Pnames = [0x8072, 0x813a, 0x813b, 0x813c, 0x813d, 0x884c, 0x884d];
      if (target === 0x0de1 && !v2Pnames.includes(pname)) { super.texParameteri(target, pname, value); return; }
      if (target !== 0x0de1 && target !== 0x806f && target !== 0x8c1a) { error(s, INVALID_ENUM); return; }
      if (![0x2800, 0x2801, 0x2802, 0x2803, 0x8072, 0x813a, 0x813b, 0x813c, 0x813d, 0x884c, 0x884d, 0x84fe].includes(pname)) { error(s, INVALID_ENUM); return; }
      const t = resource(s, this._textureForTarget(target), 'Texture'); if (!t) return;
      const word = pname === 0x813a || pname === 0x813b || pname === 0x84fe
        ? (() => { const view = new DataView(new ArrayBuffer(4)); view.setFloat32(0, Number(value), true); return view.getUint32(0, true); })()
        : value >>> 0;
      if (invoke(s, command(151, [s.activeTexture, target, pname, word]))?.ok)
        (t.parameters ||= new Map()).set(pname, value);
    }
    texParameterf(target, pname, value) {
      const s = context(this); if (!alive(s)) return;
      if ((target >>> 0) === 0x0de1) { super.texParameterf(target, pname, value); return; }
      this.texParameteri(target, pname, value);
    }
    getTexParameter(target, pname) {
      const s = context(this); if (!alive(s)) return null;
      target >>>= 0; pname >>>= 0;
      if (target === 0x0de1 && pname !== 0x912f && pname !== 0x82df
        && ![0x8072, 0x813a, 0x813b, 0x813c, 0x813d, 0x884c, 0x884d].includes(pname))
        return super.getTexParameter(target, pname);
      if (target !== 0x0de1 && target !== 0x806f && target !== 0x8c1a) { error(s, INVALID_ENUM); return null; }
      if (![0x2800, 0x2801, 0x2802, 0x2803, 0x8072, 0x813a, 0x813b, 0x813c, 0x813d, 0x884c, 0x884d, 0x84fe, 0x912f, 0x82df].includes(pname)) { error(s, INVALID_ENUM); return null; }
      const t = resource(s, this._textureForTarget(target), 'Texture'); if (!t) return null;
      if (pname === 0x912f) return !!t.immutable;
      if (pname === 0x82df) return t.immutable ? 1 : 0;
      return t.parameters?.get(pname) ?? ({ 0x2800: 0x2601, 0x2801: 0x2702, 0x2802: 0x2901, 0x2803: 0x2901, 0x8072: 0x2901, 0x813a: -1000, 0x813b: 1000, 0x813c: 0, 0x813d: 1000, 0x884c: 0, 0x884d: 0x0201, 0x84fe: 1 })[pname];
    }
    generateMipmap(target) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (target === 0x0de1) { super.generateMipmap(target); return; }
      if (target !== 0x806f && target !== 0x8c1a) { error(s, INVALID_ENUM); return; }
      if (!resource(s, this._textureForTarget(target), 'Texture')) return;
      invoke(s, command(152, [s.activeTexture, target]));
    }
    deleteFramebuffer(framebuffer) {
      const s = context(this);
      super.deleteFramebuffer(framebuffer);
      if (s.readFramebuffer === framebuffer) s.readFramebuffer = null;
    }
    createQuery() { return create(this, 'Query', 107); }
    deleteQuery(query) {
      const s = context(this);
      if (remove(this, query, 'Query', 108)) {
        for (const [target, active] of s.activeQueries) if (active === query) s.activeQueries.delete(target);
      }
    }
    isQuery(query) {
      const s = context(this); if (!alive(s)) return false;
      if (objectData(query)?.deleted) return false;
      const d = resource(s, query, 'Query', false, true);
      if (!d || d.deleted) return false;
      return !!intReply(s, command(109, [d.id]));
    }
    beginQuery(target, query) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (![0x8c2f, 0x8d6a, 0x8c88].includes(target)) { error(s, INVALID_ENUM); return; }
      const d = resource(s, query, 'Query'); if (!d) return;
      if (s.activeQueries.has(target) || [...s.activeQueries.values()].includes(query)) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(110, [target, d.id]))?.ok) s.activeQueries.set(target, query);
    }
    endQuery(target) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (![0x8c2f, 0x8d6a, 0x8c88].includes(target)) { error(s, INVALID_ENUM); return; }
      if (!s.activeQueries.has(target)) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(111, [target]))?.ok) s.activeQueries.delete(target);
    }
    getQuery(target, pname) {
      const s = context(this); if (!alive(s)) return null;
      target >>>= 0; pname >>>= 0;
      if (![0x8c2f, 0x8d6a, 0x8c88].includes(target) || pname !== 0x8865) { error(s, INVALID_ENUM); return null; }
      return s.activeQueries.get(target) || null;
    }
    getQueryParameter(query, pname) {
      const s = context(this); if (!alive(s)) return null;
      pname >>>= 0;
      if (pname !== 0x8866 && pname !== 0x8867) { error(s, INVALID_ENUM); return null; }
      const d = resource(s, query, 'Query'); if (!d) return null;
      if ([...s.activeQueries.values()].includes(query)) { error(s, INVALID_OPERATION); return null; }
      const reply = invoke(s, command(112, [d.id, pname]))?.replies[0];
      if (!reply || reply.length !== 4) return null;
      const value = new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true);
      return pname === 0x8867 ? !!value : value;
    }
    createSampler() { return create(this, 'Sampler', 113); }
    deleteSampler(sampler) {
      const s = context(this);
      if (remove(this, sampler, 'Sampler', 114)) {
        for (const [unit, bound] of s.samplers) if (bound === sampler) s.samplers.delete(unit);
      }
    }
    isSampler(sampler) {
      const s = context(this); if (!alive(s)) return false;
      if (objectData(sampler)?.deleted) return false;
      const d = resource(s, sampler, 'Sampler', false, true);
      if (!d || d.deleted) return false;
      return !!intReply(s, command(115, [d.id]));
    }
    bindSampler(unit, sampler) {
      const s = context(this); if (!alive(s)) return;
      unit >>>= 0;
      if (unit >= s.maxTextureUnits) { error(s, INVALID_VALUE); return; }
      const d = resource(s, sampler, 'Sampler', true); if (d === undefined) return;
      if (invoke(s, command(116, [unit, d?.id || 0]))?.ok) {
        if (sampler) s.samplers.set(unit, sampler); else s.samplers.delete(unit);
      }
    }
    _samplerParameter(sampler, pname, value, isFloat) {
      const s = context(this); if (!alive(s)) return;
      pname >>>= 0;
      if (![0x2800, 0x2801, 0x2802, 0x2803, 0x8072, 0x813a, 0x813b, 0x884c, 0x884d].includes(pname)) { error(s, INVALID_ENUM); return; }
      const d = resource(s, sampler, 'Sampler'); if (!d) return;
      let word;
      if (isFloat) {
        const view = new DataView(new ArrayBuffer(4));
        view.setFloat32(0, Number(value), true);
        word = view.getUint32(0, true);
      } else word = value >>> 0;
      invoke(s, command(117, [d.id, pname, word, isFloat ? 1 : 0]));
    }
    samplerParameteri(sampler, pname, param) { this._samplerParameter(sampler, pname, param, false); }
    samplerParameterf(sampler, pname, param) { this._samplerParameter(sampler, pname, param, true); }
    getSamplerParameter(sampler, pname) {
      const s = context(this); if (!alive(s)) return null;
      pname >>>= 0;
      if (![0x2800, 0x2801, 0x2802, 0x2803, 0x8072, 0x813a, 0x813b, 0x884c, 0x884d].includes(pname)) { error(s, INVALID_ENUM); return null; }
      const d = resource(s, sampler, 'Sampler'); if (!d) return null;
      const reply = query(s, command(118, [d.id, pname]));
      if (!reply || reply.length !== 4) return null;
      const view = new DataView(reply.buffer, reply.byteOffset, 4);
      return pname === 0x813a || pname === 0x813b ? view.getFloat32(0, true) : view.getInt32(0, true);
    }
    fenceSync(condition, flags) {
      const s = context(this); if (!alive(s)) return null;
      condition >>>= 0; flags >>>= 0;
      if (condition !== 0x9117) { error(s, INVALID_ENUM); return null; }
      if (flags !== 0) { error(s, INVALID_VALUE); return null; }
      return create(this, 'Sync', 119);
    }
    deleteSync(sync) { remove(this, sync, 'Sync', 120); }
    isSync(sync) {
      const s = context(this); if (!alive(s)) return false;
      if (objectData(sync)?.deleted) return false;
      const d = resource(s, sync, 'Sync', false, true);
      if (!d || d.deleted) return false;
      return !!intReply(s, command(121, [d.id]));
    }
    clientWaitSync(sync, flags, timeout) {
      const s = context(this); if (!alive(s)) return 0x911d;
      flags >>>= 0;
      if (flags & ~1) { error(s, INVALID_VALUE); return 0x911d; }
      const d = resource(s, sync, 'Sync'); if (!d) return 0x911d;
      let value = Number(timeout);
      if (!Number.isFinite(value) || value < 0) value = 0;
      const lo = value >= 18446744073709551616 ? 0xffffffff : Math.floor(value % 4294967296);
      const hi = value >= 18446744073709551616 ? 0xffffffff : Math.floor(value / 4294967296);
      const reply = query(s, command(122, [d.id, flags, lo, hi]));
      if (!reply || reply.length !== 4) return 0x911d;
      return new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true);
    }
    waitSync(sync, flags, timeout) {
      const s = context(this); if (!alive(s)) return;
      flags >>>= 0;
      if (flags !== 0) { error(s, INVALID_VALUE); return; }
      if (Number(timeout) < 18446744073709551616 && Number(timeout) !== 0xffffffffffffffff) { error(s, INVALID_VALUE); return; }
      const d = resource(s, sync, 'Sync'); if (!d) return;
      invoke(s, command(124, [d.id]));
    }
    getSyncParameter(sync, pname) {
      const s = context(this); if (!alive(s)) return null;
      pname >>>= 0;
      if (![0x9112, 0x9113, 0x9114, 0x9115].includes(pname)) { error(s, INVALID_ENUM); return null; }
      const d = resource(s, sync, 'Sync'); if (!d) return null;
      return intReply(s, command(123, [d.id, pname]));
    }
    _indexedBinding(target, index, buffer, offset, size, ranged) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0; index >>>= 0;
      if (target !== 0x8a11 && target !== 0x8c8e) { error(s, INVALID_ENUM); return; }
      const max = target === 0x8a11 ? parameter(s, 0x8a2f) : parameter(s, 0x8c8b);
      if (max !== null && index >= max) { error(s, INVALID_VALUE); return; }
      const b = resource(s, buffer, 'Buffer', true); if (b === undefined) return;
      if (b && b.target && b.target !== target) { error(s, INVALID_OPERATION); return; }
      offset = signedOffset(offset); size = signedOffset(size);
      if (ranged && buffer) {
        if (offset < 0 || size <= 0) { error(s, INVALID_VALUE); return; }
        const alignment = target === 0x8a11 ? (parameter(s, 0x8a34) || 1) : 4;
        if (offset % alignment) { error(s, INVALID_VALUE); return; }
      }
      const payload = ranged
        ? command(127, [target, index, b?.id || 0, offset, size])
        : command(126, [target, index, b?.id || 0]);
      if (invoke(s, payload)?.ok) {
        if (b) { b.target = target; b.bound = true; }
        if (buffer) {
          s.bufferBindings.set(target, buffer);
          s.indexedBindings.set(target + ':' + index, { buffer, offset: ranged ? offset : 0, size: ranged ? size : 0 });
        } else {
          s.bufferBindings.delete(target);
          s.indexedBindings.delete(target + ':' + index);
        }
      }
    }
    bindBufferBase(target, index, buffer) { this._indexedBinding(target, index, buffer, 0, 0, false); }
    bindBufferRange(target, index, buffer, offset, size) { this._indexedBinding(target, index, buffer, offset, size, true); }
    getIndexedParameter(target, index) {
      const s = context(this); if (!alive(s)) return null;
      target >>>= 0; index >>>= 0;
      const kinds = { 0x8a28: [0x8a11, 'buffer'], 0x8a29: [0x8a11, 'offset'], 0x8a2a: [0x8a11, 'size'],
        0x8c8f: [0x8c8e, 'buffer'], 0x8c84: [0x8c8e, 'offset'], 0x8c85: [0x8c8e, 'size'] };
      const kind = kinds[target];
      if (!kind) { error(s, INVALID_ENUM); return null; }
      const max = kind[0] === 0x8a11 ? parameter(s, 0x8a2f) : parameter(s, 0x8c8b);
      if (max !== null && index >= max) { error(s, INVALID_VALUE); return null; }
      const entry = s.indexedBindings.get(kind[0] + ':' + index);
      if (kind[1] === 'buffer') return entry?.buffer || null;
      return entry ? entry[kind[1]] : 0;
    }
    getUniformBlockIndex(program, uniformBlockName) {
      const s = context(this); if (!alive(s)) return 4294967295;
      const p = resource(s, program, 'Program'); if (!p) return 4294967295;
      const name = String(uniformBlockName);
      if (!nameValid(s, name)) return 4294967295;
      const reply = invoke(s, named(128, p.id, name))?.replies[0];
      return reply?.length === 4 ? new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true) : 4294967295;
    }
    uniformBlockBinding(program, uniformBlockIndex, uniformBlockBinding) {
      const s = context(this); if (!alive(s)) return;
      const p = resource(s, program, 'Program'); if (!p) return;
      uniformBlockIndex >>>= 0; uniformBlockBinding >>>= 0;
      const blocks = intReply(s, command(64, [p.id, 0x8a36]));
      if (uniformBlockIndex >= blocks) { error(s, INVALID_VALUE); return; }
      const max = parameter(s, 0x8a2f);
      if (max !== null && uniformBlockBinding >= max) { error(s, INVALID_VALUE); return; }
      invoke(s, command(129, [p.id, uniformBlockIndex, uniformBlockBinding]));
    }
    _blockReply(s, payload) {
      const reply = invoke(s, payload)?.replies[0];
      if (!reply || reply.length !== 264) return null;
      const view = new DataView(reply.buffer, reply.byteOffset, 264);
      const count = view.getUint32(0, true);
      const values = [];
      for (let i = 0; i < count; i++) values.push(view.getInt32(4 + i * 4, true));
      return values;
    }
    getActiveUniformBlockParameter(program, uniformBlockIndex, pname) {
      const s = context(this); if (!alive(s)) return null;
      pname >>>= 0;
      if (![0x8a3f, 0x8a40, 0x8a41, 0x8a42, 0x8a43, 0x8a44, 0x8a46].includes(pname)) { error(s, INVALID_ENUM); return null; }
      const p = resource(s, program, 'Program'); if (!p) return null;
      uniformBlockIndex >>>= 0;
      const blocks = intReply(s, command(64, [p.id, 0x8a36]));
      if (uniformBlockIndex >= blocks) { error(s, INVALID_VALUE); return null; }
      const values = this._blockReply(s, command(130, [p.id, uniformBlockIndex, pname]));
      if (!values) return null;
      if (pname === 0x8a43) return s.owner.uintArray(values.map(value => value >>> 0));
      if (pname === 0x8a44 || pname === 0x8a46) return !!values[0];
      return values[0] ?? 0;
    }
    getActiveUniformBlockName(program, uniformBlockIndex) {
      const s = context(this); if (!alive(s)) return null;
      const p = resource(s, program, 'Program'); if (!p) return null;
      uniformBlockIndex >>>= 0;
      const blocks = intReply(s, command(64, [p.id, 0x8a36]));
      if (uniformBlockIndex >= blocks) { error(s, INVALID_VALUE); return null; }
      const reply = invoke(s, command(143, [p.id, uniformBlockIndex]))?.replies[0];
      if (!reply || reply.length !== 264) return null;
      const length = new DataView(reply.buffer, reply.byteOffset, 4).getUint32(0, true);
      return decoder.decode(reply.subarray(4, 4 + length));
    }
    getUniformIndices(program, uniformNames) {
      const s = context(this); if (!alive(s)) return null;
      const p = resource(s, program, 'Program'); if (!p) return null;
      const names = Array.from(uniformNames, String);
      if (!names.length || names.length > 64 || names.some(name => !nameValid(s, name))) return null;
      const parts = [command(131, [p.id, names.length])];
      for (const name of names) {
        const text = encoder.encode(name);
        parts.push(command(0, [text.length]).subarray(1), text);
      }
      const values = this._blockReply(s, append(parts));
      return values ? s.owner.array(values.map(value => value >>> 0)) : null;
    }
    getActiveUniforms(program, uniformIndices, pname) {
      const s = context(this); if (!alive(s)) return null;
      pname >>>= 0;
      if (![0x8a37, 0x8a38, 0x8a3a, 0x8a3b, 0x8a3c, 0x8a3d, 0x8a3e].includes(pname)) { error(s, INVALID_ENUM); return null; }
      const p = resource(s, program, 'Program'); if (!p) return null;
      const indices = Array.from(uniformIndices, value => value >>> 0);
      if (!indices.length || indices.length > 64) { error(s, INVALID_VALUE); return null; }
      const values = this._blockReply(s, command(132, [p.id, pname, indices.length, ...indices]));
      if (!values) return null;
      return s.owner.array(pname === 0x8a3e ? values.map(Boolean) : values);
    }
    createTransformFeedback() { return create(this, 'TransformFeedback', 133); }
    deleteTransformFeedback(transformFeedback) {
      const s = context(this);
      if (remove(this, transformFeedback, 'TransformFeedback', 134) && s.transformFeedback === transformFeedback)
        s.transformFeedback = null;
    }
    isTransformFeedback(transformFeedback) {
      const s = context(this); if (!alive(s)) return false;
      if (objectData(transformFeedback)?.deleted) return false;
      const d = resource(s, transformFeedback, 'TransformFeedback', false, true);
      if (!d || d.deleted) return false;
      return !!intReply(s, command(135, [d.id]));
    }
    bindTransformFeedback(target, transformFeedback) {
      const s = context(this); if (!alive(s)) return;
      target >>>= 0;
      if (target !== 0x8e22) { error(s, INVALID_ENUM); return; }
      if (s.tfActive && !s.tfPaused) { error(s, INVALID_OPERATION); return; }
      const d = resource(s, transformFeedback, 'TransformFeedback', true); if (d === undefined) return;
      if (invoke(s, command(136, [d?.id || 0]))?.ok) s.transformFeedback = transformFeedback;
    }
    beginTransformFeedback(primitiveMode) {
      const s = context(this); if (!alive(s)) return;
      primitiveMode >>>= 0;
      if (![0, 1, 4].includes(primitiveMode)) { error(s, INVALID_ENUM); return; }
      if (s.tfActive) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(137, [primitiveMode]))?.ok) { s.tfActive = true; s.tfPaused = false; }
    }
    endTransformFeedback() {
      const s = context(this); if (!alive(s)) return;
      if (!s.tfActive) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(138))?.ok) { s.tfActive = false; s.tfPaused = false; }
    }
    pauseTransformFeedback() {
      const s = context(this); if (!alive(s)) return;
      if (!s.tfActive || s.tfPaused) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(139))?.ok) s.tfPaused = true;
    }
    resumeTransformFeedback() {
      const s = context(this); if (!alive(s)) return;
      if (!s.tfActive || !s.tfPaused) { error(s, INVALID_OPERATION); return; }
      if (invoke(s, command(140))?.ok) s.tfPaused = false;
    }
    transformFeedbackVaryings(program, varyings, bufferMode) {
      const s = context(this); if (!alive(s)) return;
      bufferMode >>>= 0;
      if (bufferMode !== 0x8c8c && bufferMode !== 0x8c8d) { error(s, INVALID_ENUM); return; }
      const p = resource(s, program, 'Program'); if (!p) return;
      const names = Array.from(varyings, String);
      if (names.length > 64 || names.some(name => !nameValid(s, name))) return;
      const parts = [command(141, [p.id, bufferMode, names.length])];
      for (const name of names) {
        const text = encoder.encode(name);
        parts.push(command(0, [text.length]).subarray(1), text);
      }
      invoke(s, append(parts));
    }
    getTransformFeedbackVarying(program, index) {
      const s = context(this); if (!alive(s)) return null;
      const p = resource(s, program, 'Program'); if (!p) return null;
      index >>>= 0;
      const count = intReply(s, command(64, [p.id, 0x8c83]));
      if (index >= count) { error(s, INVALID_VALUE); return null; }
      const reply = invoke(s, command(142, [p.id, index]))?.replies[0];
      if (!reply || reply.length !== 268) return null;
      const view = new DataView(reply.buffer, reply.byteOffset, 268);
      const length = view.getUint32(8, true);
      return s.owner.activeInfo(view.getInt32(0, true), view.getUint32(4, true), decoder.decode(reply.subarray(12, 12 + length)));
    }
    getInternalformatParameter(target, internalformat, pname) {
      const s = context(this); if (!alive(s)) return null;
      target >>>= 0; pname >>>= 0;
      if (target !== 0x8d41 || pname !== 0x80a9) { error(s, INVALID_ENUM); return null; }
      const max = parameter(s, 0x8d57) || 0;
      const values = [];
      for (let v = max; v >= 1; v = Math.floor(v / 2)) values.push(v);
      values.push(0);
      return s.owner.intArray(values);
    }
  }
  function textureUpload(gl, sub, args) {
    const s = context(gl); if (!alive(s)) return;
    const imageOverload = args.length === (sub ? 7 : 6);
    if (!imageOverload && args.length !== 9) throw new TypeError('Invalid texture upload arguments');
    let target, level, internalFormat, width, height, border = 0, format, type, pixels, x = 0, y = 0;
    if (imageOverload) {
      if (sub) [target, level, x, y, format, type, pixels] = args;
      else [target, level, internalFormat, format, type, pixels] = args;
    } else if (sub) [target, level, x, y, width, height, format, type, pixels] = args;
    else [target, level, internalFormat, width, height, border, format, type, pixels] = args;
    target >>>= 0; level |= 0; format >>>= 0; type >>>= 0; x |= 0; y |= 0;
    if (target !== 0x0de1 || format !== 0x1908 || type !== 0x1401 || !sub && (internalFormat >>> 0) !== format && !(s.version === 2 && (internalFormat >>> 0) === 0x8058)) { error(s, INVALID_ENUM); return; }
    if (level !== 0 || !sub && (border | 0) !== 0) { error(s, INVALID_VALUE); return; }
    const t = resource(s, s.textures.get(s.activeTexture), 'Texture'); if (!t) return;
    let image;
    if (imageOverload) {
      image = imagePixels(s, pixels); if (!image) return;
      width = image.width; height = image.height;
    } else { width |= 0; height |= 0; }
    if (width < 0 || height < 0 || width > 4096 || height > 4096) { error(s, INVALID_VALUE); return; }
    if (sub) {
      if (t.width === undefined) { error(s, INVALID_OPERATION); return; }
      if (x < 0 || y < 0 || x + width > t.width || y + height > t.height) { error(s, INVALID_VALUE); return; }
    }
    const size = width * height * 4;
    if (size > 8388608) { error(s, OUT_OF_MEMORY); return; }
    if (!imageOverload && pixels == null && !sub) {
      if (invoke(s, command(76, [s.activeTexture, width, height]))?.ok) assignRecord(t, { width, height });
      return;
    }
    let data = image ? image.data : pixels instanceof Uint8Array ? pixels : null;
    if (!data) { error(s, INVALID_OPERATION); return; }
    const row = width * 4, stride = image ? row : Math.ceil(row / s.unpackAlignment) * s.unpackAlignment;
    if (data.length < (height ? stride * (height - 1) + row : 0)) { error(s, INVALID_OPERATION); return; }
    if (stride !== row) {
      const compact = bytes(size); for (let rowIndex = 0; rowIndex < height; rowIndex++) compact.set(data.subarray(rowIndex * stride, rowIndex * stride + row), rowIndex * row); data = compact;
    } else data = data.subarray(0, size);
    if (s.unpackFlip || s.unpackPremultiply) {
      const converted = bytes(size);
      for (let rowIndex = 0; rowIndex < height; rowIndex++) {
        const destination = (s.unpackFlip ? height - 1 - rowIndex : rowIndex) * row;
        converted.set(data.subarray(rowIndex * row, (rowIndex + 1) * row), destination);
      }
      if (s.unpackPremultiply) for (let offset = 0; offset < converted.length; offset += 4) {
        const alpha = converted[offset + 3] / 255;
        converted[offset] = Math.round(converted[offset] * alpha);
        converted[offset + 1] = Math.round(converted[offset + 1] * alpha);
        converted[offset + 2] = Math.round(converted[offset + 2] * alpha);
      }
      data = converted;
    }
    if (size <= 131072) {
      const payload = sub ? [s.activeTexture, x, y, width, height, size] : [s.activeTexture, width, height, size];
      if (invoke(s, append([command(sub ? 60 : 26, payload), data]))?.ok && !sub) assignRecord(t, { width, height });
      return;
    }
    if (!sub) {
      if (!invoke(s, command(76, [s.activeTexture, width, height]))?.ok) return;
      assignRecord(t, { width, height });
    }
    const rowsPerUpload = Math.floor(131072 / row);
    for (let firstRow = 0; firstRow < height; firstRow += rowsPerUpload) {
      const rows = Math.min(rowsPerUpload, height - firstRow);
      const patch = data.subarray(firstRow * row, (firstRow + rows) * row);
      if (!invoke(s, append([command(60, [s.activeTexture, x, y + firstRow, width, rows, patch.length]), patch]))?.ok) return;
    }
  }

  for (const [name, value] of Object.entries(constants)) {
    Object.defineProperty(WebGLRenderingContext, name, { value, enumerable: true });
    Object.defineProperty(WebGLRenderingContext.prototype, name, { value, enumerable: true });
  }
  Object.defineProperty(WebGLRenderingContext.prototype, Symbol.toStringTag, { value: 'WebGLRenderingContext', configurable: true });
  const constants2 = {
    READ_BUFFER: 0x0c02, UNPACK_ROW_LENGTH: 0x0cf2, UNPACK_SKIP_ROWS: 0x0cf3, UNPACK_SKIP_PIXELS: 0x0cf4,
    PACK_ROW_LENGTH: 0x0d02, PACK_SKIP_ROWS: 0x0d03, PACK_SKIP_PIXELS: 0x0d04,
    COLOR: 0x1800, DEPTH: 0x1801, STENCIL: 0x1802, RED: 0x1903,
    RGB8: 0x8051, RGBA8: 0x8058, RGB10_A2: 0x8059, TEXTURE_BINDING_3D: 0x806a,
    UNPACK_SKIP_IMAGES: 0x806d, UNPACK_IMAGE_HEIGHT: 0x806e, TEXTURE_3D: 0x806f,
    TEXTURE_WRAP_R: 0x8072, MAX_3D_TEXTURE_SIZE: 0x8073, UNSIGNED_INT_2_10_10_10_REV: 0x8368,
    MAX_ELEMENTS_VERTICES: 0x80e8, MAX_ELEMENTS_INDICES: 0x80e9,
    TEXTURE_MIN_LOD: 0x813a, TEXTURE_MAX_LOD: 0x813b, TEXTURE_BASE_LEVEL: 0x813c, TEXTURE_MAX_LEVEL: 0x813d,
    MIN: 0x8007, MAX: 0x8008, DEPTH_COMPONENT24: 0x81a6, MAX_TEXTURE_LOD_BIAS: 0x84fd,
    TEXTURE_COMPARE_MODE: 0x884c, TEXTURE_COMPARE_FUNC: 0x884d, COMPARE_REF_TO_TEXTURE: 0x884e,
    CURRENT_QUERY: 0x8865, QUERY_RESULT: 0x8866, QUERY_RESULT_AVAILABLE: 0x8867,
    STREAM_READ: 0x88e1, STREAM_COPY: 0x88e2, STATIC_READ: 0x88e5, STATIC_COPY: 0x88e6,
    DYNAMIC_READ: 0x88e9, DYNAMIC_COPY: 0x88ea, MAX_DRAW_BUFFERS: 0x8824,
    MAX_FRAGMENT_UNIFORM_COMPONENTS: 0x8b49, MAX_VERTEX_UNIFORM_COMPONENTS: 0x8b4a,
    MAX_VARYING_COMPONENTS: 0x8b4b, UNIFORM_BUFFER: 0x8a11, UNIFORM_BUFFER_BINDING: 0x8a28,
    UNIFORM_BUFFER_START: 0x8a29, UNIFORM_BUFFER_SIZE: 0x8a2a, MAX_VERTEX_UNIFORM_BLOCKS: 0x8a2b,
    MAX_FRAGMENT_UNIFORM_BLOCKS: 0x8a2d, MAX_COMBINED_UNIFORM_BLOCKS: 0x8a2e,
    MAX_UNIFORM_BUFFER_BINDINGS: 0x8a2f, MAX_UNIFORM_BLOCK_SIZE: 0x8a30,
    MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS: 0x8a31, MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS: 0x8a33,
    UNIFORM_BUFFER_OFFSET_ALIGNMENT: 0x8a34, ACTIVE_UNIFORM_BLOCK_MAX_NAME_LENGTH: 0x8a35,
    ACTIVE_UNIFORM_BLOCKS: 0x8a36, UNIFORM_BLOCK_BINDING: 0x8a3f, UNIFORM_BLOCK_DATA_SIZE: 0x8a40,
    UNIFORM_TYPE: 0x8a37, UNIFORM_SIZE: 0x8a38, UNIFORM_BLOCK_INDEX: 0x8a3a,
    UNIFORM_OFFSET: 0x8a3b, UNIFORM_ARRAY_STRIDE: 0x8a3c, UNIFORM_MATRIX_STRIDE: 0x8a3d,
    UNIFORM_IS_ROW_MAJOR: 0x8a3e,
    UNIFORM_BLOCK_ACTIVE_UNIFORMS: 0x8a42, UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES: 0x8a43,
    UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER: 0x8a44, UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER: 0x8a46,
    OBJECT_TYPE: 0x9112, SYNC_CONDITION: 0x9113, SYNC_STATUS: 0x9114, SYNC_FLAGS: 0x9115,
    SYNC_FENCE: 0x9116, SYNC_GPU_COMMANDS_COMPLETE: 0x9117, UNSIGNALED: 0x9118, SIGNALED: 0x9119,
    ALREADY_SIGNALED: 0x911a, TIMEOUT_EXPIRED: 0x911b, CONDITION_SATISFIED: 0x911c, WAIT_FAILED: 0x911d,
    SYNC_FLUSH_COMMANDS_BIT: 1, MAX_SERVER_WAIT_TIMEOUT: 0x9111, TIMEOUT_IGNORED: 0xFFFFFFFFFFFFFFFF,
    MAX_CLIENT_WAIT_TIMEOUT_WEBGL: 0x9247,
    VERTEX_ATTRIB_ARRAY_INTEGER: 0x88fd, VERTEX_ATTRIB_ARRAY_DIVISOR: 0x88fe,
    ANY_SAMPLES_PASSED: 0x8c2f, ANY_SAMPLES_PASSED_CONSERVATIVE: 0x8d6a, SAMPLER_BINDING: 0x8919,
    RGB10_A2UI: 0x906f, TEXTURE_IMMUTABLE_FORMAT: 0x912f, MAX_ELEMENT_INDEX: 0x8d6b,
    TEXTURE_IMMUTABLE_LEVELS: 0x82df, MAX_SAMPLES: 0x8d57,
    HALF_FLOAT: 0x140b, RG: 0x8227, RG_INTEGER: 0x8228, R8: 0x8229, RG8: 0x822b,
    R16F: 0x822d, R32F: 0x822e, RG16F: 0x822f, RG32F: 0x8230, R8I: 0x8231, R8UI: 0x8232,
    R16I: 0x8233, R16UI: 0x8234, R32I: 0x8235, R32UI: 0x8236, RG8I: 0x8237, RG8UI: 0x8238,
    RG16I: 0x8239, RG16UI: 0x823a, RG32I: 0x823b, RG32UI: 0x823c,
    RGBA32F: 0x8814, RGB32F: 0x8815, RGBA16F: 0x881a, RGB16F: 0x881b,
    R11F_G11F_B10F: 0x8c3a, RGB9_E5: 0x8c3d, SRGB8: 0x8c41, SRGB8_ALPHA8: 0x8c43,
    TEXTURE_2D_ARRAY: 0x8c1a, TEXTURE_BINDING_2D_ARRAY: 0x8c1d, MAX_ARRAY_TEXTURE_LAYERS: 0x88ff,
    TRANSFORM_FEEDBACK_BUFFER_MODE: 0x8c7f, MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS: 0x8c80,
    TRANSFORM_FEEDBACK_VARYINGS: 0x8c83, TRANSFORM_FEEDBACK_BUFFER_START: 0x8c84,
    TRANSFORM_FEEDBACK_BUFFER_SIZE: 0x8c85, TRANSFORM_FEEDBACK_PRIMITIVES_WRITTEN: 0x8c88,
    RASTERIZER_DISCARD: 0x8c89, MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS: 0x8c8a,
    MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS: 0x8c8b, INTERLEAVED_ATTRIBS: 0x8c8c,
    SEPARATE_ATTRIBS: 0x8c8d, TRANSFORM_FEEDBACK_BUFFER: 0x8c8e,
    TRANSFORM_FEEDBACK_BUFFER_BINDING: 0x8c8f, TRANSFORM_FEEDBACK: 0x8e22,
    TRANSFORM_FEEDBACK_PAUSED: 0x8e23, TRANSFORM_FEEDBACK_ACTIVE: 0x8e24,
    TRANSFORM_FEEDBACK_BINDING: 0x8e25,
    COPY_READ_BUFFER: 0x8f36, COPY_WRITE_BUFFER: 0x8f37, COPY_READ_BUFFER_BINDING: 0x8f36,
    COPY_WRITE_BUFFER_BINDING: 0x8f37, PIXEL_PACK_BUFFER: 0x88eb, PIXEL_UNPACK_BUFFER: 0x88ec,
    PIXEL_PACK_BUFFER_BINDING: 0x88ed, PIXEL_UNPACK_BUFFER_BINDING: 0x88ec,
    FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER: 0x8cd4, FRAMEBUFFER_INCOMPLETE_MULTISAMPLE: 0x8d56,
    MAX_COLOR_ATTACHMENTS: 0x8cdf, DEPTH_STENCIL_ATTACHMENT: 0x821a,
    DEPTH24_STENCIL8: 0x88f0, UNSIGNED_INT_24_8: 0x84fa, DEPTH_COMPONENT32F: 0x8cac,
    DEPTH32F_STENCIL8: 0x8cad, FLOAT_32_UNSIGNED_INT_24_8_REV: 0x8dad,
    FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING: 0x8210, FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE: 0x8211,
    FRAMEBUFFER_ATTACHMENT_RED_SIZE: 0x8212, FRAMEBUFFER_ATTACHMENT_GREEN_SIZE: 0x8213,
    FRAMEBUFFER_ATTACHMENT_BLUE_SIZE: 0x8214, FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE: 0x8215,
    FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE: 0x8216, FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE: 0x8217,
    UNSIGNED_NORMALIZED: 0x8c17, DRAW_FRAMEBUFFER_BINDING: 0x8ca6, READ_FRAMEBUFFER: 0x8ca8,
    DRAW_FRAMEBUFFER: 0x8ca9, READ_FRAMEBUFFER_BINDING: 0x8caa, RENDERBUFFER_SAMPLES: 0x8cab,
    SAMPLER_3D: 0x8b5f, SAMPLER_2D_SHADOW: 0x8b62, SAMPLER_2D_ARRAY: 0x8dc1,
    SAMPLER_2D_ARRAY_SHADOW: 0x8dc4, SAMPLER_CUBE_SHADOW: 0x8dc5, INT_SAMPLER_2D: 0x8dca,
    INT_SAMPLER_3D: 0x8dcb, INT_SAMPLER_CUBE: 0x8dcc, INT_SAMPLER_2D_ARRAY: 0x8dcf,
    UNSIGNED_INT_SAMPLER_2D: 0x8dd2, UNSIGNED_INT_SAMPLER_3D: 0x8dd3,
    UNSIGNED_INT_SAMPLER_CUBE: 0x8dd4, UNSIGNED_INT_SAMPLER_2D_ARRAY: 0x8dd7,
    FLOAT_MAT2x3: 0x8b65, FLOAT_MAT2x4: 0x8b66, FLOAT_MAT3x2: 0x8b67, FLOAT_MAT3x4: 0x8b68,
    FLOAT_MAT4x2: 0x8b69, FLOAT_MAT4x3: 0x8b6a, UNSIGNED_INT_VEC2: 0x8dc6,
    UNSIGNED_INT_VEC3: 0x8dc7, UNSIGNED_INT_VEC4: 0x8dc8,
    MAX_PROGRAM_TEXEL_OFFSET: 0x8905, MIN_PROGRAM_TEXEL_OFFSET: 0x8904,
    MAX_FRAGMENT_INPUT_COMPONENTS: 0x9125, MAX_VERTEX_OUTPUT_COMPONENTS: 0x9122,
    VERTEX_ARRAY_BINDING: 0x85b5, INVALID_INDEX: 4294967295,
  };
  for (let i = 0; i < 16; i++) {
    constants2['DRAW_BUFFER' + i] = 0x8825 + i;
    constants2['COLOR_ATTACHMENT' + i] = 0x8ce0 + i;
  }
  for (const [name, value] of Object.entries(constants)) {
    Object.defineProperty(WebGL2RenderingContext, name, { value, enumerable: true });
    Object.defineProperty(WebGL2RenderingContext.prototype, name, { value, enumerable: true });
  }
  for (const [name, value] of Object.entries(constants2)) {
    Object.defineProperty(WebGL2RenderingContext, name, { value, enumerable: true });
    Object.defineProperty(WebGL2RenderingContext.prototype, name, { value, enumerable: true });
  }
  Object.defineProperty(WebGL2RenderingContext.prototype, Symbol.toStringTag, { value: 'WebGL2RenderingContext', configurable: true });
  globalThis.WebGL2RenderingContext = WebGL2RenderingContext;
  Object.defineProperty(WebGLActiveInfo.prototype, Symbol.toStringTag, { value: 'WebGLActiveInfo', configurable: true });
  Object.defineProperty(WebGLShaderPrecisionFormat.prototype, Symbol.toStringTag, { value: 'WebGLShaderPrecisionFormat', configurable: true });
  globalThis.WebGLContextEvent = WebGLContextEvent;
  globalThis.WebGLRenderingContext = WebGLRenderingContext;
  globalThis.WebGLActiveInfo = WebGLActiveInfo;
  globalThis.WebGLShaderPrecisionFormat = WebGLShaderPrecisionFormat;
  // Host callbacks are installed after snapshot restore, when native ops are bound.
  __obscuraInitializeWebGL = () => {
    // Native bindings use V8's intrinsic; unmigrated JavaScript retains its actual source.
    /* NATIVE_FUNCTION_INTRINSIC */
    const bind = ops.op_native_webgl_bind_function;
    const install = (prototype, names, arities = {}) => {
      for (const name of names) {
        const descriptor = Object.getOwnPropertyDescriptor(prototype, name);
        if (!descriptor) continue;
        if (typeof descriptor.value === 'function') {
          descriptor.value = bind(descriptor.value, name, arities[name] ?? descriptor.value.length);
        } else if (descriptor.get || descriptor.set) {
          if (descriptor.get) descriptor.get = bind(descriptor.get, 'get ' + name, 0);
          if (descriptor.set) descriptor.set = bind(descriptor.set, 'set ' + name, 1);
        } else continue;
        descriptor.enumerable = true;
        Object.defineProperty(prototype, name, descriptor);
      }
    };
    install(WebGLRenderingContext.prototype,
      Object.getOwnPropertyNames(WebGLRenderingContext.prototype).filter(name => name !== 'constructor' && !name.startsWith('_')),
      { texImage2D: 6, texSubImage2D: 7 });
    install(WebGL2RenderingContext.prototype,
      Object.getOwnPropertyNames(WebGL2RenderingContext.prototype).filter(name => name !== 'constructor' && !name.startsWith('_')),
      {});
    install(HTMLCanvasElement.prototype, ['getContext', 'toDataURL', 'toBlob', 'width', 'height'],
      { getContext: 1, toDataURL: 0, toBlob: 1 });
  };
  // Returned wrappers and scheduled callbacks belong to the context's realm.
  const owner = {
    resource(kind, state) { return new classes[kind](token, state); },
    array: ownerArray,
    floatArray(values) { return new OwnerFloat32Array(values); },
    intArray(values) { return new OwnerInt32Array(values); },
    uintArray(values) { return new OwnerUint32Array(values); },
    activeInfo(size, type, name) { return new WebGLActiveInfo(token, size, type, name); },
    precision(min, max, value) { return new WebGLShaderPrecisionFormat(token, min, max, value); },
    debugRendererInfo() { return createObject(debugRendererInfoPrototype); },
    present(s) { scheduleMicrotask(() => { s.presentQueued = false; present(s); }); },
    lost(s) {
      scheduleMicrotask(() => {
        const event = new WebGLContextEvent('webglcontextlost', { cancelable: true, statusMessage: 'Native graphics context lost' });
        s.canvas.dispatchEvent(event);
      });
    }
  };
  return function __obscuraCreateWebGL(canvas, options, version) {
    if (typeof ops.op_native_webgl_create !== 'function') return null;
    version = version === 2 ? 2 : 1;
    if (version === 2 && typeof _identityValue === 'function' && _identityValue('webgl2') === false) {
      const event = new WebGLContextEvent('webglcontextcreationerror', { statusMessage: 'WebGL 2 is not available' });
      canvas.dispatchEvent(event); return null;
    }
    if (options != null && typeof options !== 'object' && typeof options !== 'function') throw new TypeError('WebGL context attributes must be an object');
    const attributes = { version };
    for (const name of ['alpha', 'depth', 'stencil', 'antialias', 'premultipliedAlpha', 'preserveDrawingBuffer', 'failIfMajorPerformanceCaveat', 'desynchronized']) {
      const value = options?.[name];
      if (value !== undefined) attributes[name] = !!value;
    }
    const powerPreference = options?.powerPreference;
    if (powerPreference !== undefined) attributes.powerPreference = String(powerPreference);
    evictOldestContexts();
    let created;
    try { created = ops.op_native_webgl_create(canvasNid(canvas), _realmFrameId, JSON.stringify(attributes)); }
    catch (_) { return null; }
    if (!created?.ok) {
      const event = new WebGLContextEvent('webglcontextcreationerror', { statusMessage: created?.message || 'Native graphics unavailable' });
      canvas.dispatchEvent(event); return null;
    }
    const state = { __proto__: recordPrototype, canvas, frameId: _realmFrameId, owner, attributes: created.attributes, version, lost: false, lossError: false, errors: new Set(), next: { __proto__: recordPrototype },
      arrayBuffer: null, elementBuffer: null, program: null, framebuffer: null, readFramebuffer: null, readBuffer: null, renderbuffer: null,
      textures: new Map(), activeTexture: 0, attributesState: new Map(), enabledAttributes: new Set(),
      samplers: new Map(), activeQueries: new Map(), bufferBindings: new Map(), indexedBindings: new Map(),
      textures3d: new Map(), texturesArray: new Map(),
      transformFeedback: null, tfActive: false, tfPaused: false,
      unpackFlip: false, unpackPremultiply: false, unpackColorSpace: 0x9244, packAlignment: 4, unpackAlignment: 4,
      presentQueued: false, debugRendererInfo: null, extensions: null, vertexArray: null, drawBuffers: null };
    state.maxAttributes = parameter(state, 0x8869);
    state.maxTextureUnits = parameter(state, 0x8b4d);
    if (!state.maxAttributes || !state.maxTextureUnits || state.lost) { lose(state); return null; }
    liveContexts.push(state);
    return version === 2 ? new WebGL2RenderingContext(token, state) : new WebGLRenderingContext(token, state);
  };
})();
