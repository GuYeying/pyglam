
# 🧑‍🎤 pyglam

High\-performance **Python bindings** for the **glam** Rust linear algebra library\.
A simple, fast, SIMD\-optimized 3D math library for games, graphics, and simulations\.

---

## About

**pyglam** is a thin, zero\-cost Python interface for
[bitshifter/glam\-rs](https://github.com/bitshifter/glam-rs)
— the industry\-leading Rust math library used in Bevy, macroquad, and many Rust game engines\.

It brings **native Rust performance** directly into Python with:

- Clean Pythonic API

- Full `f32` / `f64` support

- SIMD acceleration on x86 / x86\_64 / aarch64

- Column\-major matrices \&amp; column vectors

- Zero\-overhead function calls

---

## Features

### Single‑precision \(`f32`\)

- Vectors: `Vec2`, `Vec3`, `Vec4`

- Matrices: `Mat3`, `Mat4`

- Quaternion: `Quat`

### Double‑precision \(`f64`\)

- Vectors: `DVec2`, `DVec3`, `DVec4`

- Matrices: `DMat3`, `DMat4`

- Quaternion: `DQuat`

All types exactly match the **glam** API behavior and memory layout\.

---

## Supported Operations

### Vectors

- Addition, subtraction, scalar multiply/divide

- Dot product

- Length \&amp; normalization

- Component access \(`x`, `y`, `z`, `w`\)

### Matrices

- Construction \&amp; identity

- Matrix multiplication \(`@`\)

- Scalar multiplication

- Transpose

- Inverse

### Quaternions

- From axis\-angle

- Quaternion multiplication

- Vector rotation

- Inversion \&amp; normalization

---

## Example

```python
from pyglam.mat4 import Mat4
from pyglam.vec4 import Vec4

mat = Mat4.identity()

mat2 = Mat4.identity()
mat_mul = mat @ mat2

vec = Vec4(1.0, 2.0, 3.0, 1.0)
result = mat @ vec
print("mat × vec:", result.x, result.y, result.z, result.w)

inv_mat = mat.inverse()
tp_mat = mat.transpose()
```

---

## Conventions \(Same as glam\)

- **Column\-major memory order**

- **Coordinate system agnostic**

- **No generic hacks — clean, static types**

- **1:1 API compatibility with glam**

---

## Performance

- SIMD optimized where available

- Zero Python overhead for basic math

- Same performance characteristics as Rust glam

---

## License

This project is licensed under either of:

- Apache License, Version 2\.0

- MIT license

---

## Contribution

Contributions are welcome\!
Unless you explicitly state otherwise, any contribution you submit will be dual\-licensed as above\.

---

## Attribution

All math internals are ported from:

- [glam\-rs](https://github.com/bitshifter/glam-rs) © bitshifter

- [DirectXMath](https://learn.microsoft.com/en-us/windows/win32/dxmath/ovw-directxmath) © Microsoft

- [Realtime Math](https://github.com/nfrechette/rtm) © Nicholas Frechette

---