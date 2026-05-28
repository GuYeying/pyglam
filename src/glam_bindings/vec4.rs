use pyo3::prelude::*;
use glam::{Vec4,DVec4};


// -------------------------------------------------------------------------
//  Vec4 (f32)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "Vec4")]
#[derive(Clone, Copy)]
pub struct PyVec4(pub Vec4);

#[pymethods]
impl PyVec4 {
    #[new]
    fn new(x: f32, y: f32, z: f32,w: f32) -> Self { Self(Vec4::new(x, y, z, w)) }

    #[getter]
    fn x(&self) -> f32 { self.0.x }
    #[getter]
    fn y(&self) -> f32 { self.0.y }
    #[getter]
    fn z(&self) -> f32 { self.0.z }
    #[getter]
    fn w(&self) -> f32 { self.0.w }

    fn __add__(&self, other: &PyVec4) -> Self { Self(self.0 + other.0) }
    fn __sub__(&self, other: &PyVec4) -> Self { Self(self.0 - other.0) }
    fn __mul__(&self, s: f32) -> Self { Self(self.0 * s) }
    fn __truediv__(&self, s: f32) -> Self { Self(self.0 / s) }

    fn dot(&self, other: &PyVec4) -> f32 { self.0.dot(other.0) }
    fn length(&self) -> f32 { self.0.length() }
    fn normalize(&self) -> Self { Self(self.0.normalize()) }
}




// -------------------------------------------------------------------------
//  Vec4 (f64)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "DVec4")]
#[derive(Clone, Copy)]
pub struct PyDVec4(pub DVec4);

#[pymethods]
impl PyDVec4 {
    #[new]
    fn new(x: f64, y: f64, z:f64, w:f64) -> Self { Self(DVec4::new(x, y, z, w)) }

    #[getter]
    fn x(&self) -> f64 { self.0.x }
    #[getter]
    fn y(&self) -> f64 { self.0.y }
    #[getter]
    fn z(&self) -> f64 { self.0.z }
    #[getter]
    fn w(&self) -> f64 { self.0.w }

    fn __add__(&self, other: &PyDVec4) -> Self { Self(self.0 + other.0) }
    fn __sub__(&self, other: &PyDVec4) -> Self { Self(self.0 - other.0) }
    fn __mul__(&self, s: f64) -> Self { Self(self.0 * s) }
    fn __truediv__(&self, s: f64) -> Self { Self(self.0 / s) }

    fn dot(&self, other: &PyDVec4) -> f64 { self.0.dot(other.0) }
    fn length(&self) -> f64 { self.0.length() }
    fn normalize(&self) -> Self { Self(self.0.normalize()) }
}