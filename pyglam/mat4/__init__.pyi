from __future__ import annotations

class Vec4:...
class DVec4:...

class Mat4:
    """
    4x4 single-precision (f32) matrix from glam
    Column-major order
    """

    def __new__(
        cls,
        m00: float, m01: float, m02: float, m03: float,
        m10: float, m11: float, m12: float, m13: float,
        m20: float, m21: float, m22: float, m23: float,
        m30: float, m31: float, m32: float, m33: float,
    ) -> Mat4:
        """Create a new Mat4 from 16 column-major values"""
        ...

    @staticmethod
    def identity() -> Mat4:
        """Return the identity matrix"""
        ...

    # ------------------------------
    # 标准 Python 运算符
    # ------------------------------
    def __matmul__(self, other: Mat4 | Vec4) -> Mat4 | Vec4:
        """Matrix multiplication: self @ other (mat @ mat / mat @ vec)"""
        ...

    def __mul__(self, scalar: float) -> Mat4:
        """Matrix-scalar multiplication: self * scalar"""
        ...

    def __rmul__(self, scalar: float) -> Mat4:
        """Scalar-matrix multiplication: scalar * self"""
        ...

    def inverse(self) -> Mat4:
        """Return the inverse of this matrix"""
        ...

    def transpose(self) -> Mat4:
        """Return the transpose of this matrix"""
        ...


class DMat4:
    """
    4x4 double-precision (f64) matrix from glam
    Column-major order
    """

    def __new__(
        cls,
        m00: float, m01: float, m02: float, m03: float,
        m10: float, m11: float, m12: float, m13: float,
        m20: float, m21: float, m22: float, m23: float,
        m30: float, m31: float, m32: float, m33: float,
    ) -> DMat4:
        """Create a new DMat4 from 16 column-major values"""
        ...

    @staticmethod
    def identity() -> DMat4:
        """Return the identity matrix"""
        ...

    # ------------------------------
    # 标准 Python 运算符
    # ------------------------------
    def __matmul__(self, other: DMat4 | DVec4) -> DMat4 | DVec4:
        """Matrix multiplication: self @ other (mat @ mat / mat @ vec)"""
        ...

    def __mul__(self, scalar: float) -> DMat4:
        """Matrix-scalar multiplication: self * scalar"""
        ...

    def __rmul__(self, scalar: float) -> DMat4:
        """Scalar-matrix multiplication: scalar * self"""
        ...

    def inverse(self) -> DMat4:
        """Return the inverse of this matrix"""
        ...

    def transpose(self) -> DMat4:
        """Return the transpose of this matrix"""
        ...

__all__ = ["Mat4", "DMat4"]