
use glam::{Mat4, DMat4};
use pyo3::prelude::*;
use crate::glam_bindings::vec4::{PyDVec4, PyVec4};

// -------------------------------------------------------------------------
//  Mat4 (f32)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "Mat4")]
#[derive(Clone, Copy)]
pub struct PyMat4(pub Mat4);

#[pymethods]
impl PyMat4 {
    #[new]
    fn new(
        m00: f32, m01: f32, m02: f32, m03: f32,
        m10: f32, m11: f32, m12: f32, m13: f32,
        m20: f32, m21: f32, m22: f32, m23: f32,
        m30: f32, m31: f32, m32: f32, m33: f32,
    ) -> Self {
        Self(Mat4::from_cols_array(&[
            m00, m01, m02, m03,
            m10, m11, m12, m13,
            m20, m21, m22, m23,
            m30, m31, m32, m33,
        ]))
    }

    #[staticmethod]
    fn identity() -> Self {
        Self(Mat4::IDENTITY)
    }

    // ------------------------------
    // Python 标准运算符
    // ------------------------------
    fn __matmul__(
        &self,
        py: Python<'_>,
        other: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {

        // Mat4 @ Mat4
        if let Ok(mat) = other.extract::<PyMat4>() {
            let result = PyMat4(self.0 * mat.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        // Mat4 @ Vec4
        if let Ok(vec) = other.extract::<PyVec4>() {
            let result = PyVec4(self.0 * vec.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        Err(pyo3::exceptions::PyTypeError::new_err(
            "Mat4 @ only supports Mat4 or Vec4",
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
//  DMat4 (f64)
// -------------------------------------------------------------------------
#[pyclass(from_py_object, name = "DMat4")]
#[derive(Clone, Copy)]
pub struct PyDMat4(pub DMat4);

#[pymethods]
impl PyDMat4 {
    #[new]
    fn new(
        m00: f64, m01: f64, m02: f64, m03: f64,
        m10: f64, m11: f64, m12: f64, m13: f64,
        m20: f64, m21: f64, m22: f64, m23: f64,
        m30: f64, m31: f64, m32: f64, m33: f64,
    ) -> Self {
        Self(DMat4::from_cols_array(&[
            m00, m01, m02, m03,
            m10, m11, m12, m13,
            m20, m21, m22, m23,
            m30, m31, m32, m33,
        ]))
    }

    #[staticmethod]
    fn identity() -> Self {
        Self(DMat4::IDENTITY)
    }

    // ------------------------------
    // Python 标准运算符 ✅
    // ------------------------------

    /// @ 矩阵 × 矩阵
    fn __matmul__(
        &self,
        py: Python<'_>,
        other: &Bound<'_, PyAny>,
    ) -> PyResult<Py<PyAny>> {

        // Mat4 @ Mat4
        if let Ok(mat) = other.extract::<PyDMat4>() {
            let result = PyDMat4(self.0 * mat.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        // Mat4 @ Vec4
        if let Ok(vec) = other.extract::<PyDVec4>() {
            let result = PyDVec4(self.0 * vec.0);
            return Ok(Py::new(py, result)?.into_any());
        }

        Err(pyo3::exceptions::PyTypeError::new_err(
            "Mat4 @ only supports Mat4 or Vec4",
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