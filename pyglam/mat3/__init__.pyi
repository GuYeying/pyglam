from __future__ import annotations

class Vec3:...
class DVec3:...

class Mat3:
    """
    3x3 single-precision (f32) matrix from glam
    Column-major order
    """

    def __new__(
        cls,
        m00: float, m01: float, m02: float,
        m10: float, m11: float, m12: float,
        m20: float, m21: float, m22: float,
    ) -> Mat3:
        """Create a new Mat3 from 9 column-major values"""
        ...

    @staticmethod
    def identity() -> Mat3:
        """Return the identity matrix"""
        ...

    # ------------------------------
    # 标准 Python 运算符
    # ------------------------------
    def __matmul__(self, other: Mat3 | Vec3) -> Mat3 | Vec3:
        """Matrix multiplication: self @ other (mat @ mat / mat @ vec)"""
        ...

    def __mul__(self, scalar: float) -> Mat3:
        """Matrix-scalar multiplication: self * scalar"""
        ...

    def __rmul__(self, scalar: float) -> Mat3:
        """Scalar-matrix multiplication: scalar * self"""
        ...

    def inverse(self) -> Mat3:
        """Return the inverse of this matrix"""
        ...

    def transpose(self) -> Mat3:
        """Return the transpose of this matrix"""
        ...


class DMat3:
    """
    3x3 double-precision (f64) matrix from glam
    Column-major order
    """

    def __new__(
        cls,
        m00: float, m01: float, m02: float,
        m10: float, m11: float, m12: float,
        m20: float, m21: float, m22: float,
    ) -> DMat3:
        """Create a new DMat3 from 9 column-major values"""
        ...

    @staticmethod
    def identity() -> DMat3:
        """Return the identity matrix"""
        ...

    # ------------------------------
    # 标准 Python 运算符
    # ------------------------------
    def __matmul__(self, other: DMat3 | DVec3) -> DMat3 | DVec3:
        """Matrix multiplication: self @ other (mat @ mat / mat @ vec)"""
        ...

    def __mul__(self, scalar: float) -> DMat3:
        """Matrix-scalar multiplication: self * scalar"""
        ...

    def __rmul__(self, scalar: float) -> DMat3:
        """Scalar-matrix multiplication: scalar * self"""
        ...

    def inverse(self) -> DMat3:
        """Return the inverse of this matrix"""
        ...

    def transpose(self) -> DMat3:
        """Return the transpose of this matrix"""
        ...

__all__ = ["Mat3", "DMat3"]