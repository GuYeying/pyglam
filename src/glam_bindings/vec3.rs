use pyo3::prelude::*;
use glam::{Vec3,DVec3};


// -------------------------------------------------------------------------
//  Vec3 (f32)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "Vec3")]
#[derive(Clone, Copy)]
pub struct PyVec3(pub Vec3);

#[pymethods]
impl PyVec3 {
    #[new]
    fn new(x: f32, y: f32, z: f32) -> Self { Self(Vec3::new(x, y, z)) }

    #[getter]
    fn x(&self) -> f32 { self.0.x }
    #[getter]
    fn y(&self) -> f32 { self.0.y }
    #[getter]
    fn z(&self) -> f32 { self.0.z }

    fn __add__(&self, other: &PyVec3) -> Self { Self(self.0 + other.0) }
    fn __sub__(&self, other: &PyVec3) -> Self { Self(self.0 - other.0) }
    fn __mul__(&self, s: f32) -> Self { Self(self.0 * s) }
    fn __truediv__(&self, s: f32) -> Self { Self(self.0 / s) }

    fn dot(&self, other: &PyVec3) -> f32 { self.0.dot(other.0) }
    fn length(&self) -> f32 { self.0.length() }
    fn normalize(&self) -> Self { Self(self.0.normalize()) }
}




// -------------------------------------------------------------------------
//  Vec3 (f64)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "DVec3")]
#[derive(Clone, Copy)]
pub struct PyDVec3(pub DVec3);

#[pymethods]
impl PyDVec3 {
    #[new]
    fn new(x: f64, y: f64, z:f64) -> Self { Self(DVec3::new(x, y, z)) }

    #[getter]
    fn x(&self) -> f64 { self.0.x }
    #[getter]
    fn y(&self) -> f64 { self.0.y }
    #[getter]
    fn z(&self) -> f64 { self.0.z }

    fn __add__(&self, other: &PyDVec3) -> Self { Self(self.0 + other.0) }
    fn __sub__(&self, other: &PyDVec3) -> Self { Self(self.0 - other.0) }
    fn __mul__(&self, s: f64) -> Self { Self(self.0 * s) }
    fn __truediv__(&self, s: f64) -> Self { Self(self.0 / s) }

    fn dot(&self, other: &PyDVec3) -> f64 { self.0.dot(other.0) }
    fn length(&self) -> f64 { self.0.length() }
    fn normalize(&self) -> Self { Self(self.0.normalize()) }
}