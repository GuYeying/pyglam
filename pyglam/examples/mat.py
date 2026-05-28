from pyglam.mat4 import Mat4
from pyglam.vec4 import Vec4

# 单位矩阵
mat = Mat4.identity()
print("单位矩阵创建成功")

# 矩阵 × 矩阵
mat2 = Mat4.identity()
mat_mul = mat @ mat2

# 矩阵 × 向量
vec = Vec4(1.0, 2.0, 3.0, 1.0)
result = mat @ vec
print("矩阵 × 向量结果:", result.x, result.y, result.z, result.w)

# 逆矩阵 / 转置
inv_mat = mat.inverse()
tp_mat = mat.transpose()