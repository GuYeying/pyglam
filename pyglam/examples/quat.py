from pyglam.quat import Quat
from pyglam.vec3 import Vec3

# 旋转轴 + 角度（弧度）
axis = Vec3(0.0, 1.0, 0.0)
angle = 1.5708  # ~90 度

# 从轴角创建四元数
q = Quat.from_axis_angle(axis, angle)
print("四元数 xyzw:", q.x, q.y, q.z, q.w)

# 旋转一个向量
v = Vec3(1.0, 0.0, 0.0)
v_rotated = q.mul_vec3(v)
print("旋转后向量:", v_rotated.x, v_rotated.y, v_rotated.z)

# 四元数乘法、逆、标准化
q2 = Quat.identity()
q_mul = q * q2
q_inv = q.inverse()
q_norm = q.normalize()