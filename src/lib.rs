use pyo3::prelude::*;
use pyo3::types::PyDict;

mod glam_bindings;

use glam_bindings::vec2::{PyVec2, PyDVec2};
use glam_bindings::vec3::{PyVec3, PyDVec3};
use glam_bindings::vec4::{PyVec4, PyDVec4};
use glam_bindings::mat3::{PyMat3, PyDMat3};
use glam_bindings::mat4::{PyMat4, PyDMat4};
use glam_bindings::quat::{PyQuat, PyDQuat};

#[pymodule]
fn pyglam(py: Python<'_>, module: &Bound<'_, PyModule>) -> PyResult<()> {
    // 获取 sys.modules —— 必须这么写
    let sys = py.import("sys")?;
    let modules: Bound<PyDict> = Bound::cast_into(sys.getattr("modules")?)?;

    // ==========================
    // vec2
    // ==========================
    let vec2 = PyModule::new(py, "pyglam.vec2")?;
    vec2.add_class::<PyVec2>()?;
    vec2.add_class::<PyDVec2>()?;
    modules.set_item("pyglam.vec2", &vec2)?;
    module.add_submodule(&vec2)?;

    // ==========================
    // vec3
    // ==========================
    let vec3 = PyModule::new(py, "pyglam.vec3")?;
    vec3.add_class::<PyVec3>()?;
    vec3.add_class::<PyDVec3>()?;
    modules.set_item("pyglam.vec3", &vec3)?;
    module.add_submodule(&vec3)?;

    // ==========================
    // vec4
    // ==========================
    let vec4 = PyModule::new(py, "pyglam.vec4")?;
    vec4.add_class::<PyVec4>()?;
    vec4.add_class::<PyDVec4>()?;
    modules.set_item("pyglam.vec4", &vec4)?;
    module.add_submodule(&vec4)?;

    // ==========================
    // mat3
    // ==========================
    let mat3 = PyModule::new(py, "pyglam.mat3")?;
    mat3.add_class::<PyMat3>()?;
    mat3.add_class::<PyDMat3>()?;
    modules.set_item("pyglam.mat3", &mat3)?;
    module.add_submodule(&mat3)?;

    // ==========================
    // mat4
    // ==========================
    let mat4 = PyModule::new(py, "pyglam.mat4")?;
    mat4.add_class::<PyMat4>()?;
    mat4.add_class::<PyDMat4>()?;
    modules.set_item("pyglam.mat4", &mat4)?;
    module.add_submodule(&mat4)?;

    // ==========================
    // quat
    // ==========================
    let quat = PyModule::new(py, "pyglam.quat")?;
    quat.add_class::<PyQuat>()?;
    quat.add_class::<PyDQuat>()?;
    modules.set_item("pyglam.quat", &quat)?;
    module.add_submodule(&quat)?;

    Ok(())
}