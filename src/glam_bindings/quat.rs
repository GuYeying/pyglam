use pyo3::prelude::*;
use glam::{Quat, DQuat};
use crate::glam_bindings::vec3::{PyVec3, PyDVec3};

// -------------------------------------------------------------------------
//  Quat (f32) 四元数
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "Quat")]
#[derive(Clone, Copy)]
pub struct PyQuat(pub Quat);

#[pymethods]
impl PyQuat {
    #[new]
    fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self(Quat::from_xyzw(x, y, z, w))
    }

    #[staticmethod]
    pub fn identity() -> Self {
        Self(Quat::IDENTITY)
    }

    // 从轴角创建旋转
    #[staticmethod]
    pub fn from_axis_angle(axis: &PyVec3, angle: f32) -> Self {
        Self(Quat::from_axis_angle(axis.0, angle))
    }

    // 旋转向量
    pub fn mul_vec3(&self, v: &PyVec3) -> PyVec3 {
        PyVec3(self.0 * v.0)
    }

    // 四元数 * 四元数
    pub fn __mul__(&self, other: &PyQuat) -> Self {
        Self(self.0 * other.0)
    }

    // 求逆
    pub fn inverse(&self) -> Self {
        Self(self.0.inverse())
    }

    // 标准化
    pub fn normalize(&self) -> Self {
        Self(self.0.normalize())
    }

    // getter
    #[getter]
    pub fn x(&self) -> f32 { self.0.x }
    #[getter]
    pub fn y(&self) -> f32 { self.0.y }
    #[getter]
    pub fn z(&self) -> f32 { self.0.z }
    #[getter]
    pub fn w(&self) -> f32 { self.0.w }
}

// -------------------------------------------------------------------------
//  DQuat (f64) 双精度四元数
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "DQuat")]
#[derive(Clone, Copy)]
pub struct PyDQuat(pub DQuat);

#[pymethods]
impl PyDQuat {
    #[new]
    fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self(DQuat::from_xyzw(x, y, z, w))
    }

    #[staticmethod]
    pub fn identity() -> Self {
        Self(DQuat::IDENTITY)
    }

    #[staticmethod]
    pub fn from_axis_angle(axis: &PyDVec3, angle: f64) -> Self {
        Self(DQuat::from_axis_angle(axis.0, angle))
    }

    pub fn mul_dvec3(&self, v: &PyDVec3) -> PyDVec3 {
        PyDVec3(self.0 * v.0)
    }

    pub fn __mul__(&self, other: &PyDQuat) -> Self {
        Self(self.0 * other.0)
    }

    pub fn inverse(&self) -> Self {
        Self(self.0.inverse())
    }

    pub fn normalize(&self) -> Self {
        Self(self.0.normalize())
    }

    #[getter]
    pub fn x(&self) -> f64 { self.0.x }
    #[getter]
    pub fn y(&self) -> f64 { self.0.y }
    #[getter]
    pub fn z(&self) -> f64 { self.0.z }
    #[getter]
    pub fn w(&self) -> f64 { self.0.w }
}