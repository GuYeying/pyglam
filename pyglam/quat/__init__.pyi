from __future__ import annotations




class Vec3:...
class DVec3:...

class Quat:
    """Single-precision quaternion (f32) from glam"""
    def __new__(cls, x: float, y: float, z: float, w: float) -> Quat:
        """Create quaternion from x, y, z, w components"""
        ...

    @staticmethod
    def identity() -> Quat:
        """Identity quaternion (no rotation)"""
        ...

    @staticmethod
    def from_axis_angle(axis: Vec3, angle: float) -> Quat:
        """Create rotation quaternion from axis + angle (radians)"""
        ...

    def mul_vec3(self, v: Vec3) -> Vec3:
        """Rotate a Vec3 by this quaternion"""
        ...

    def __mul__(self, other: Quat) -> Quat:
        """Quaternion multiplication"""
        ...

    def inverse(self) -> Quat:
        """Inverse of this quaternion"""
        ...

    def normalize(self) -> Quat:
        """Return normalized (unit) quaternion"""
        ...

    @property
    def x(self) -> float: ...
    @property
    def y(self) -> float: ...
    @property
    def z(self) -> float: ...
    @property
    def w(self) -> float: ...

class DQuat:
    """Double-precision quaternion (f64) from glam"""
    def __new__(cls, x: float, y: float, z: float, w: float) -> DQuat:
        """Create quaternion from x, y, z, w components"""
        ...

    @staticmethod
    def identity() -> DQuat:
        """Identity quaternion (no rotation)"""
        ...

    @staticmethod
    def from_axis_angle(axis: DVec3, angle: float) -> DQuat:
        """Create rotation quaternion from axis + angle (radians)"""
        ...

    def mul_dvec3(self, v: DVec3) -> DVec3:
        """Rotate a DVec3 by this quaternion"""
        ...

    def __mul__(self, other: DQuat) -> DQuat:
        """Quaternion multiplication"""
        ...

    def inverse(self) -> DQuat:
        """Inverse of this quaternion"""
        ...

    def normalize(self) -> DQuat:
        """Return normalized (unit) quaternion"""
        ...

    @property
    def x(self) -> float: ...
    @property
    def y(self) -> float: ...
    @property
    def z(self) -> float: ...
    @property
    def w(self) -> float: ...


__all__ = ["Quat", "DQuat"]