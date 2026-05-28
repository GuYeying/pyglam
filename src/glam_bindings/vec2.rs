use pyo3::prelude::*;
use glam::{Vec2,DVec2};


// -------------------------------------------------------------------------
//  Vec2 (f32)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "Vec2")]
#[derive(Clone, Copy)]
pub struct PyVec2(pub Vec2);

#[pymethods]
impl PyVec2 {
    #[new]
    fn new(x: f32, y: f32) -> Self { Self(Vec2::new(x, y)) }

    #[getter]
    fn x(&self) -> f32 { self.0.x }
    #[getter]
    fn y(&self) -> f32 { self.0.y }

    fn __add__(&self, other: &PyVec2) -> Self { Self(self.0 + other.0) }
    fn __sub__(&self, other: &PyVec2) -> Self { Self(self.0 - other.0) }
    fn __mul__(&self, s: f32) -> Self { Self(self.0 * s) }
    fn __truediv__(&self, s: f32) -> Self { Self(self.0 / s) }

    fn dot(&self, other: &PyVec2) -> f32 { self.0.dot(other.0) }
    fn length(&self) -> f32 { self.0.length() }
    fn normalize(&self) -> Self { Self(self.0.normalize()) }
}




// -------------------------------------------------------------------------
//  Vec2 (f64)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "DVec2")]
#[derive(Clone, Copy)]
pub struct PyDVec2(pub DVec2);

#[pymethods]
impl PyDVec2 {
    #[new]
    fn new(x: f64, y: f64) -> Self { Self(DVec2::new(x, y)) }

    #[getter]
    fn x(&self) -> f64 { self.0.x }
    #[getter]
    fn y(&self) -> f64 { self.0.y }

    fn __add__(&self, other: &PyDVec2) -> Self { Self(self.0 + other.0) }
    fn __sub__(&self, other: &PyDVec2) -> Self { Self(self.0 - other.0) }
    fn __mul__(&self, s: f64) -> Self { Self(self.0 * s) }
    fn __truediv__(&self, s: f64) -> Self { Self(self.0 / s) }

    fn dot(&self, other: &PyDVec2) -> f64 { self.0.dot(other.0) }
    fn length(&self) -> f64 { self.0.length() }
    fn normalize(&self) -> Self { Self(self.0.normalize()) }
}