use pyo3::prelude::*;
use glam::{Mat3, DMat3};
use crate::glam_bindings::vec3::{PyDVec3, PyVec3};

// -------------------------------------------------------------------------
//  Mat3 (f32)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "Mat3")]
#[derive(Clone, Copy)]
pub struct PyMat3(pub Mat3);

#[pymethods]
impl PyMat3 {
    #[new]
    fn new(
        m00: f32, m01: f32, m02: f32,
        m10: f32, m11: f32, m12: f32,
        m20: f32, m21: f32, m22: f32,
    ) -> Self {
        Self(Mat3::from_cols_array(&[
            m00, m01, m02,
            m10, m11, m12,
            m20, m21, m22,
        ]))
    }

    #[staticmethod]
    fn identity() -> Self {
        Self(Mat3::IDENTITY)
    }

    // ------------------------------
    // Python 标准运算符
    // ------------------------------
    fn __matmul__(
        &self,
        py: Python<'_>,
        other: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {

        // Mat3 @ Mat3
        if let Ok(mat) = other.extract::<PyMat3>() {
            let result = PyMat3(self.0 * mat.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        // Mat3 @ Vec3
        if let Ok(vec) = other.extract::<PyVec3>() {
            let result = PyVec3(self.0 * vec.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        Err(pyo3::exceptions::PyTypeError::new_err(
            "Mat3 @ only supports Mat3 or Vec3",
        ))
    }

    /// * 矩阵 × 标量
    fn __mul__(&self, scalar: f32) -> Self {
        Self(self.0 * scalar)
    }

    /// * 支持 2.0 * mat
    fn __rmul__(&self, scalar: f32) -> Self {
        Self(self.0 * scalar)
    }

    // ------------------------------
    // 工具方法
    // ------------------------------
    fn inverse(&self) -> Self {
        Self(self.0.inverse())
    }

    fn transpose(&self) -> Self {
        Self(self.0.transpose())
    }
}

// -------------------------------------------------------------------------
//  DMat3 (f64)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "DMat3")]
#[derive(Clone, Copy)]
pub struct PyDMat3(pub DMat3);

#[pymethods]
impl PyDMat3 {
    #[new]
    fn new(
        m00: f64, m01: f64, m02: f64,
        m10: f64, m11: f64, m12: f64,
        m20: f64, m21: f64, m22: f64,
    ) -> Self {
        Self(DMat3::from_cols_array(&[
            m00, m01, m02,
            m10, m11, m12,
            m20, m21, m22,
        ]))
    }

    #[staticmethod]
    fn identity() -> Self {
        Self(DMat3::IDENTITY)
    }

    // ------------------------------
    // Python 标准运算符
    // ------------------------------
    fn __matmul__(
        &self,
        py: Python<'_>,
        other: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {

        // DMat3 @ DMat3
        if let Ok(mat) = other.extract::<PyDMat3>() {
            let result = PyDMat3(self.0 * mat.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        // DMat3 @ DVec3
        if let Ok(vec) = other.extract::<PyDVec3>() {
            let result = PyDVec3(self.0 * vec.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        Err(pyo3::exceptions::PyTypeError::new_err(
            "DMat3 @ only supports DMat3 or DVec3",
        ))
    }

    /// * 矩阵 × 标量
    fn __mul__(&self, scalar: f64) -> Self {
        Self(self.0 * scalar)
    }

    /// * 支持 2.0 * mat
    fn __rmul__(&self, scalar: f64) -> Self {
        Self(self.0 * scalar)
    }

    // ------------------------------
    // 工具方法
    // ------------------------------
    fn inverse(&self) -> Self {
        Self(self.0.inverse())
    }

    fn transpose(&self) -> Self {
        Self(self.0.transpose())
    }
}