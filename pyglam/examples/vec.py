from pyglam.vec3 import Vec3, DVec3


# ------------------------------
# 单精度 Vec3
# ------------------------------
v1 = Vec3(1.0, 2.0, 3.0)
v2 = Vec3(4.0, 5.0, 6.0)

print("v1 =", v1.x, v1.y, v1.z)
print("v1 + v2 =", (v1 + v2).x, (v1 + v2).y, (v1 + v2).z)
print("v1 * 2 =", (v1 * 2).x, (v1 * 2).y, (v1 * 2).z)
print("点积 dot(v1, v2) =", v1.dot(v2))
print("长度 length =", v1.length())

v1_normalized = v1.normalize()
print("标准化后长度 =", v1_normalized.length())

# ------------------------------
# 双精度 DVec3
# ------------------------------
dv1 = DVec3(1.0, 2.0, 3.0)
dv2 = DVec3(4.0, 5.0, 6.0)
print("\ndv1 + dv2 =", (dv1 + dv2).x, (dv1 + dv2).y, (dv1 + dv2).z)