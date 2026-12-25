# build_voxpet_master_3d.py — High-precision 3D DictaOrb character & animation generator.
# Faithfully recreates pet_idle.jpg, pet_listening.jpg, pet_processing.jpg, and pet_typing.jpg.

import bpy
import bmesh
import math
import os
import sys
from pathlib import Path
from mathutils import Vector

SCRIPT_DIR = Path(__file__).resolve().parent
OUTPUT_DIR = str(SCRIPT_DIR / "assets" / "3d")
ANIM_DIR = str(SCRIPT_DIR / "assets" / "animations")
BLEND_PATH = os.path.join(OUTPUT_DIR, "voxpet_character.blend")
GLB_PATH = os.path.join(OUTPUT_DIR, "voxpet_character.glb")

os.makedirs(OUTPUT_DIR, exist_ok=True)
for state in ["idle", "listening", "processing", "typing"]:
    os.makedirs(os.path.join(ANIM_DIR, state), exist_ok=True)

PREVIEW_ONLY = "--preview" in sys.argv

# -------------------------------------------------------------
# CONSTANTS & PROPORTIONS
# -------------------------------------------------------------
HEAD_RADIUS = 1.0
VISOR_CENTER_Z = 0.02
VISOR_HALF_W = 0.56
VISOR_HALF_H = 0.45
VISOR_SUPERELLIPSE_N = 3.5
VISOR_SURF_R = 1.012
BEZEL_SURF_R = 1.007
EYE_SURF_R = 1.019
BAND_X_OFFSET = 0.42
BAND_HALF_WIDTH = 0.075
EAR_CENTER_Y = -0.04
EAR_CENTER_Z = 0.02


# -------------------------------------------------------------
# 1. SCENE, COLOR MANAGEMENT & BLOOM COMPOSITOR SETUP
# -------------------------------------------------------------
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

engine_name = (
    "BLENDER_EEVEE_NEXT"
    if "BLENDER_EEVEE_NEXT" in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items
    else "BLENDER_EEVEE"
)
scene.render.engine = engine_name
scene.render.film_transparent = True
scene.render.resolution_x = 512
scene.render.resolution_y = 512
scene.render.fps = 24

# Use Standard / Filmic with low emission strength so neon colors stay deeply saturated (not washed white)
try:
    scene.view_settings.view_transform = "Filmic"
    scene.view_settings.look = "Medium High Contrast"
except Exception:
    pass

# Compositor: Add subtle soft Fog Glow / Bloom in Blender 5.2 so neon eyes & rings radiate glow cleanly
try:
    scene.use_nodes = True
    comp_tree = bpy.data.node_groups.new("VoxComp", "CompositorNodeTree")
    comp_tree.interface.new_socket("Image", in_out="OUTPUT", socket_type="NodeSocketColor")
    scene.compositing_node_group = comp_tree

    rl = comp_tree.nodes.new("CompositorNodeRLayers")
    glare = comp_tree.nodes.new("CompositorNodeGlare")
    for menu_opt in ["FOG_GLOW", "BLOOM", "Fog Glow", "Bloom"]:
        try:
            glare.inputs["Type"].default_value = menu_opt
            break
        except Exception:
            pass
    if "Threshold" in glare.inputs:
        glare.inputs["Threshold"].default_value = 1.4
    if "Strength" in glare.inputs:
        glare.inputs["Strength"].default_value = 0.38
    if "Size" in glare.inputs:
        glare.inputs["Size"].default_value = 7
    out_node = comp_tree.nodes.new("NodeGroupOutput")
    comp_tree.links.new(rl.outputs["Image"], glare.inputs["Image"])
    comp_tree.links.new(glare.outputs["Image"], out_node.inputs["Image"])
except Exception as comp_err:
    print(f"Notice: compositor bloom skipped: {comp_err}")

# Soft studio ambient tint for clearcoat reflections without washing out dark glass
world = bpy.data.worlds.new("VoxWorld")
scene.world = world
world.use_nodes = True
bg = world.node_tree.nodes.get("Background")
if bg:
    bg.inputs[0].default_value = (0.58, 0.68, 0.80, 1.0)
    bg.inputs[1].default_value = 0.55


# -------------------------------------------------------------
# 2. PBR SHADERS & SATURATED EMISSIVE MATERIALS
# -------------------------------------------------------------
def create_pbr_mat(name, col, rough=0.12, metal=0.0, coat=1.0, spec=0.5, em_col=None, em_str=0.0, alpha=1.0):
    m = bpy.data.materials.new(name=name)
    m.use_nodes = True
    b = m.node_tree.nodes.get("Principled BSDF")
    if "Base Color" in b.inputs:
        b.inputs["Base Color"].default_value = col
    if "Roughness" in b.inputs:
        b.inputs["Roughness"].default_value = rough
    if "Metallic" in b.inputs:
        b.inputs["Metallic"].default_value = metal
    for sp in ["Specular IOR Level", "Specular"]:
        if sp in b.inputs:
            b.inputs[sp].default_value = spec
            break
    for c in ["Coat Weight", "Clearcoat"]:
        if c in b.inputs:
            b.inputs[c].default_value = coat
            break
    if "Coat Roughness" in b.inputs:
        b.inputs["Coat Roughness"].default_value = 0.025
    if "Alpha" in b.inputs:
        b.inputs["Alpha"].default_value = alpha
    if alpha < 1.0:
        m.blend_method = "BLEND" if hasattr(m, "blend_method") else "HASHED"
    if em_col and em_str > 0:
        for ec in ["Emission Color", "Emission"]:
            if ec in b.inputs:
                b.inputs[ec].default_value = em_col
                break
        if "Emission Strength" in b.inputs:
            b.inputs["Emission Strength"].default_value = em_str
    return m


mat_white = create_pbr_mat("M_WhiteArmor", (0.94, 0.96, 0.98, 1.0), rough=0.09, metal=0.02, coat=1.0)
mat_slate = create_pbr_mat("M_DarkSlate", (0.10, 0.12, 0.16, 1.0), rough=0.26, metal=0.45, coat=0.35)
mat_glass = create_pbr_mat("M_VisorOLED", (0.001, 0.002, 0.004, 1.0), rough=0.015, metal=0.0, coat=1.0, spec=0.35)

# Saturated HDR emission values (4.0-5.5 preserves deep hue while triggering Fog Glow bloom!)
mat_cyan = create_pbr_mat("M_CyanGlow", (0.0, 0.88, 1.0, 1.0), em_col=(0.0, 0.90, 1.0, 1.0), em_str=4.5)
mat_cyan_holo = create_pbr_mat(
    "M_CyanHolo", (0.0, 0.80, 1.0, 1.0), rough=0.08, coat=1.0, em_col=(0.0, 0.85, 1.0, 1.0), em_str=3.5, alpha=0.72
)
mat_amber = create_pbr_mat("M_AmberGlow", (1.0, 0.46, 0.0, 1.0), em_col=(1.0, 0.48, 0.0, 1.0), em_str=5.0)
mat_green = create_pbr_mat("M_GreenGlow", (0.02, 0.95, 0.42, 1.0), em_col=(0.02, 1.0, 0.45, 1.0), em_str=4.5)
mat_green_holo = create_pbr_mat(
    "M_GreenHolo", (0.02, 0.95, 0.45, 1.0), rough=0.05, coat=1.0, em_col=(0.02, 1.0, 0.45, 1.0), em_str=2.2, alpha=0.22
)


# -------------------------------------------------------------
# GEOMETRY MATH HELPERS
# -------------------------------------------------------------
def project_onto_sphere(x, z, radius, z_center=0.0):
    """Computes Y >= 0 on sphere of given radius centered at (0, 0, z_center)."""
    dz = z - z_center
    y_sq = max(0.01, radius * radius - x * x - dz * dz)
    return math.sqrt(y_sq)


def superellipse_scale(angle, n=VISOR_SUPERELLIPSE_N):
    """Returns radial scale factor s(theta) so (s*cos, s*sin) lies on unit superellipse."""
    c = abs(math.cos(angle))
    s = abs(math.sin(angle))
    denom = (c ** n) + (s ** n)
    if denom < 1e-8:
        return 1.0
    return denom ** (-1.0 / n)


def set_smooth_shading(obj):
    if obj.type != "MESH":
        return
    for poly in obj.data.polygons:
        poly.use_smooth = True


def build_curved_filled_shape(name, boundary_xz, mat, radius=EYE_SURF_R, thickness=0.012):
    """Builds a solid filled 3D LED badge projected seamlessly onto the curved visor glass."""
    mesh = bpy.data.meshes.new(f"{name}_Mesh")
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    bm = bmesh.new()

    cx = sum(p[0] for p in boundary_xz) / len(boundary_xz)
    cz = sum(p[1] for p in boundary_xz) / len(boundary_xz)
    center_front = bm.verts.new((cx, project_onto_sphere(cx, cz, radius), cz))

    front_ring = []
    back_ring = []
    for x, z in boundary_xz:
        yf = project_onto_sphere(x, z, radius)
        yb = yf - thickness
        front_ring.append(bm.verts.new((x, yf, z)))
        back_ring.append(bm.verts.new((x, yb, z)))

    n = len(boundary_xz)
    for i in range(n):
        nxt = (i + 1) % n
        bm.faces.new((center_front, front_ring[i], front_ring[nxt]))
        bm.faces.new((front_ring[i], back_ring[i], back_ring[nxt], front_ring[nxt]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    obj.data.materials.append(mat)
    set_smooth_shading(obj)
    obj.parent = root
    return obj


# -------------------------------------------------------------
# 3. HIGH-FIDELITY HARD-SURFACE CHARACTER GEOMETRY
# -------------------------------------------------------------
root = bpy.data.objects.new("VoxPet_MasterRoot", None)
bpy.context.collection.objects.link(root)

# A. Base Head Sphere (Glossy Porcelain Ceramic)
bpy.ops.mesh.primitive_uv_sphere_add(segments=96, ring_count=64, radius=HEAD_RADIUS, location=(0, 0, 0))
head = bpy.context.active_object
head.name = "Body_HeadSphere"
head.data.materials.append(mat_white)
set_smooth_shading(head)
head.parent = root


# B. Parametric Curved Squircle OLED Screen (Zero Stair-Stepping!)
def build_visor_screen():
    mesh = bpy.data.meshes.new("Visor_ScreenMesh")
    obj = bpy.data.objects.new("Visor_Screen", mesh)
    bpy.context.collection.objects.link(obj)
    bm = bmesh.new()

    n_seg = 72
    n_rings = 10
    center_v = bm.verts.new((0.0, VISOR_SURF_R, VISOR_CENTER_Z))

    rings = []
    for r_idx in range(1, n_rings + 1):
        t = r_idx / n_rings
        ring = []
        for s_idx in range(n_seg):
            ang = 2.0 * math.pi * s_idx / n_seg
            se = superellipse_scale(ang)
            x = t * VISOR_HALF_W * se * math.cos(ang)
            z = VISOR_CENTER_Z + t * VISOR_HALF_H * se * math.sin(ang)
            y = project_onto_sphere(x, z, VISOR_SURF_R, z_center=0.0)
            ring.append(bm.verts.new((x, y, z)))
        rings.append(ring)

    for s_idx in range(n_seg):
        nxt = (s_idx + 1) % n_seg
        bm.faces.new((center_v, rings[0][s_idx], rings[0][nxt]))

    for r_idx in range(n_rings - 1):
        for s_idx in range(n_seg):
            nxt = (s_idx + 1) % n_seg
            bm.faces.new((rings[r_idx][s_idx], rings[r_idx + 1][s_idx], rings[r_idx + 1][nxt], rings[r_idx][nxt]))

    back_ring = []
    for v in rings[-1]:
        back_ring.append(bm.verts.new((v.co.x * 0.98, v.co.y - 0.08, v.co.z)))
    for s_idx in range(n_seg):
        nxt = (s_idx + 1) % n_seg
        bm.faces.new((rings[-1][s_idx], back_ring[s_idx], back_ring[nxt], rings[-1][nxt]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    obj.data.materials.append(mat_glass)
    set_smooth_shading(obj)
    obj.parent = root
    return obj


visor_screen = build_visor_screen()


# C. Sleek Flush Squircle Bezel Rim (Metallic Slate Frame cradling the OLED)
def build_visor_bezel():
    mesh = bpy.data.meshes.new("Visor_BezelMesh")
    obj = bpy.data.objects.new("Visor_Bezel", mesh)
    bpy.context.collection.objects.link(obj)
    bm = bmesh.new()

    n_seg = 72
    profiles = [
        (0.96, 0.96, 0.975),
        (0.99, 0.99, 1.008),
        (1.04, 1.04, 1.008),
        (1.10, 1.10, 1.002),
        (1.11, 1.11, 0.960),
    ]

    rings = []
    for sw, sh, rad in profiles:
        ring = []
        for s_idx in range(n_seg):
            ang = 2.0 * math.pi * s_idx / n_seg
            se = superellipse_scale(ang)
            x = sw * VISOR_HALF_W * se * math.cos(ang)
            z = VISOR_CENTER_Z + sh * VISOR_HALF_H * se * math.sin(ang)
            y = project_onto_sphere(x, z, rad, z_center=0.0)
            ring.append(bm.verts.new((x, y, z)))
        rings.append(ring)

    for r_idx in range(len(rings) - 1):
        for s_idx in range(n_seg):
            nxt = (s_idx + 1) % n_seg
            bm.faces.new((rings[r_idx][s_idx], rings[r_idx + 1][s_idx], rings[r_idx + 1][nxt], rings[r_idx][nxt]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    obj.data.materials.append(mat_slate)
    set_smooth_shading(obj)
    obj.parent = root
    return obj


visor_bezel = build_visor_bezel()


# D. Flush Spherical Helmet Racing Bands (Embedded Armor Strips, Zero Floating!)
def build_helmet_band(side_mult, name):
    mesh = bpy.data.meshes.new(f"{name}_Mesh")
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    bm = bmesh.new()

    n_steps = 72
    x_off = side_mult * BAND_X_OFFSET
    r_in = 0.975
    r_out = 1.006

    centers = []
    for i in range(n_steps):
        ang = 2.0 * math.pi * i / n_steps
        flare = 0.90 + 0.10 * (1.0 - max(0.0, math.cos(ang)))
        u = Vector((x_off * flare, math.cos(ang) * 0.90, math.sin(ang) * 0.90)).normalized()
        centers.append(u)

    slices = []
    for i in range(n_steps):
        u = centers[i]
        u_prev = centers[(i - 1) % n_steps]
        u_next = centers[(i + 1) % n_steps]
        tangent = (u_next - u_prev).normalized()
        across = tangent.cross(u).normalized()

        w_outer = BAND_HALF_WIDTH
        w_inner = BAND_HALF_WIDTH * 1.05
        p_in_l = (u - across * w_inner).normalized() * r_in
        p_out_l = (u - across * w_outer).normalized() * r_out
        p_out_r = (u + across * w_outer).normalized() * r_out
        p_in_r = (u + across * w_inner).normalized() * r_in

        slices.append([
            bm.verts.new(p_in_l),
            bm.verts.new(p_out_l),
            bm.verts.new(p_out_r),
            bm.verts.new(p_in_r),
        ])

    for i in range(n_steps):
        nxt = (i + 1) % n_steps
        for k in range(4):
            kn = (k + 1) % 4
            bm.faces.new((slices[i][k], slices[nxt][k], slices[nxt][kn], slices[i][kn]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    bev = obj.modifiers.new("Bevel", "BEVEL")
    bev.width = 0.008
    bev.segments = 2

    obj.data.materials.append(mat_slate)
    set_smooth_shading(obj)
    obj.parent = root
    return obj


band_l = build_helmet_band(-1, "Band_Left")
band_r = build_helmet_band(1, "Band_Right")


# E. Recessed Circular Side Ear Cavities + Sculpted Ear Caps + Aerodynamic Winglets
headphones = []
ear_winglets = []


def build_ear_housing_pad(side_mult):
    mesh = bpy.data.meshes.new(f"EarHousing_Mesh_{side_mult}")
    obj = bpy.data.objects.new(f"Headphone_Housing_{side_mult}", mesh)
    bpy.context.collection.objects.link(obj)
    bm = bmesh.new()

    n_seg = 48
    max_ang = math.radians(25)
    center_dir = Vector((side_mult, EAR_CENTER_Y, EAR_CENTER_Z)).normalized()
    up_ref = Vector((0, 0, 1))
    b1 = center_dir.cross(up_ref).normalized()
    b2 = b1.cross(center_dir).normalized()

    ring_specs = [
        (0.05, 1.006),
        (0.45, 1.006),
        (0.85, 1.006),
        (0.96, 1.005),
        (1.00, 0.980),
    ]
    rings = []
    for frac, rad in ring_specs:
        theta = frac * max_ang
        ring = []
        for s_idx in range(n_seg):
            phi = 2.0 * math.pi * s_idx / n_seg
            radial_vec = b1 * math.cos(phi) + b2 * math.sin(phi)
            p = (center_dir * math.cos(theta) + radial_vec * math.sin(theta)).normalized() * rad
            ring.append(bm.verts.new(p))
        rings.append(ring)

    center_v = bm.verts.new(center_dir * 1.006)
    for s_idx in range(n_seg):
        nxt = (s_idx + 1) % n_seg
        bm.faces.new((center_v, rings[0][s_idx], rings[0][nxt]))

    for r_idx in range(len(rings) - 1):
        for s_idx in range(n_seg):
            nxt = (s_idx + 1) % n_seg
            bm.faces.new((rings[r_idx][s_idx], rings[r_idx + 1][s_idx], rings[r_idx + 1][nxt], rings[r_idx][nxt]))

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()

    obj.data.materials.append(mat_slate)
    set_smooth_shading(obj)
    obj.parent = root
    return obj


for side in [-1, 1]:
    x = side * 0.98
    rot_y = math.radians(90 * side)

    housing = build_ear_housing_pad(side)
    headphones.append(housing)

    bpy.ops.mesh.primitive_cylinder_add(
        radius=0.31, depth=0.07, vertices=48,
        location=(x, EAR_CENTER_Y, EAR_CENTER_Z),
        rotation=(0, rot_y, 0),
    )
    cup = bpy.context.active_object
    cup.name = f"Headphone_Base_{side}"
    cup.data.materials.append(mat_slate)
    set_smooth_shading(cup)
    cup.parent = root
    headphones.append(cup)

    bpy.ops.mesh.primitive_torus_add(
        major_radius=0.275, minor_radius=0.036, major_segments=48, minor_segments=16,
        location=(x + 0.042 * side, EAR_CENTER_Y, EAR_CENTER_Z),
        rotation=(0, rot_y, 0),
    )
    ring = bpy.context.active_object
    ring.name = f"Headphone_Ring_{side}"
    ring.data.materials.append(mat_cyan)
    set_smooth_shading(ring)
    ring.parent = root
    headphones.append(ring)

    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=48, ring_count=32, radius=1.0,
        location=(x + 0.095 * side, EAR_CENTER_Y, EAR_CENTER_Z),
    )
    cap = bpy.context.active_object
    cap.name = f"Headphone_Cap_{side}"
    cap.scale = (0.10, 0.245, 0.245)
    bpy.ops.object.transform_apply(scale=True)
    cap.data.materials.append(mat_white)
    set_smooth_shading(cap)
    cap.parent = root
    headphones.append(cap)

    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=32, ring_count=24, radius=1.0,
        location=(x + 0.10 * side, EAR_CENTER_Y - 0.14, EAR_CENTER_Z + 0.25),
    )
    fin = bpy.context.active_object
    fin.name = f"Headphone_Fin_{side}"
    fin.scale = (0.045, 0.095, 0.23)
    fin.rotation_euler = (math.radians(-35), 0, math.radians(-10 * side))
    bpy.ops.object.transform_apply(scale=True)
    fin.data.materials.append(mat_white)
    set_smooth_shading(fin)
    fin.parent = root
    headphones.append(fin)
    ear_winglets.append(fin)


# -------------------------------------------------------------
# 4. SURFACE-CONFORMING GLOWING DIGITAL FACIAL EXPRESSIONS
# -------------------------------------------------------------
def make_visor_curve(name, pts_xz, mat, bevel=0.025, radii=None, cyclic=False):
    curve_data = bpy.data.curves.new(name, type="CURVE")
    curve_data.dimensions = "3D"
    curve_data.bevel_depth = bevel
    curve_data.bevel_resolution = 6
    curve_data.use_fill_caps = True
    curve_data.resolution_u = 16

    spline = curve_data.splines.new("BEZIER")
    spline.use_cyclic_u = cyclic
    spline.bezier_points.add(len(pts_xz) - 1)

    for idx, (x, z) in enumerate(pts_xz):
        y = project_onto_sphere(x, z, EYE_SURF_R, z_center=0.0)
        bp = spline.bezier_points[idx]
        bp.co = (x, y, z)
        bp.handle_left_type = "AUTO"
        bp.handle_right_type = "AUTO"
        if radii:
            bp.radius = radii[idx]

    obj = bpy.data.objects.new(name, curve_data)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat)
    obj.parent = root
    return obj


def make_crescent_pts(x_center, z_center, width, height, upward=False, n_pts=7):
    pts = []
    radii = []
    for i in range(n_pts):
        t = (i / (n_pts - 1)) * 2.0 - 1.0
        x = x_center + t * width
        curve_y = (1.0 - t * t) * height
        z = z_center + (curve_y if upward else -curve_y)
        pts.append((x, z))
        radii.append(0.45 + 0.60 * (1.0 - t * t))
    return pts, radii


# 1. IDLE: Sleepy Cyan Crescent Arches (◡ ◡)
p_l, r_l = make_crescent_pts(-0.18, 0.055, width=0.105, height=0.052, upward=False)
p_r, r_r = make_crescent_pts(0.18, 0.055, width=0.105, height=0.052, upward=False)
eye_idle_l = make_visor_curve("Eye_Idle_L", p_l, mat_cyan, bevel=0.025, radii=r_l)
eye_idle_r = make_visor_curve("Eye_Idle_R", p_r, mat_cyan, bevel=0.025, radii=r_r)

# 2. LISTENING: Solid Filled Cute Rounded D-Shaped Eyes + Smile
def make_cute_dome_pts(x_c, z_c, rx, rz, n_arc=16):
    pts = []
    # Top arch
    for i in range(n_arc + 1):
        ang = math.pi * i / n_arc
        pts.append((x_c + rx * math.cos(ang), z_c + rz * math.sin(ang)))
    # Slightly curved bottom cheek edge
    for i in range(1, 6):
        t = -1.0 + 2.0 * (i / 6.0)
        pts.append((x_c + rx * t, z_c - 0.15 * rz * (1.0 - t * t)))
    return pts


eye_listen_l = build_curved_filled_shape(
    "Eye_Listen_L", make_cute_dome_pts(-0.18, 0.045, 0.095, 0.115), mat_cyan
)
eye_listen_r = build_curved_filled_shape(
    "Eye_Listen_R", make_cute_dome_pts(0.18, 0.045, 0.095, 0.115), mat_cyan
)
pm_l, rm_l = make_crescent_pts(0.0, -0.055, width=0.075, height=0.042, upward=False)
mouth_listen = make_visor_curve("Mouth_Listen", pm_l, mat_cyan, bevel=0.020, radii=rm_l)

# 3. PROCESSING: Asymmetric Amber Thinking Eyes (Viewer Left=Half-Lidded Skeptical, Viewer Right=Wide + Raised Brow)
# Note: From camera at +X looking toward origin, +X is viewer's LEFT and -X is viewer's RIGHT!
def make_half_lid_pts(x_c, z_c, rx, rz, n_arc=16):
    pts = []
    # Bottom half oval
    for i in range(n_arc + 1):
        ang = math.pi + math.pi * i / n_arc
        pts.append((x_c + rx * math.cos(ang), z_c + rz * math.sin(ang)))
    return pts


def make_full_oval_pts(x_c, z_c, rx, rz, n_pts=20):
    return [(x_c + rx * math.cos(2 * math.pi * i / n_pts), z_c + rz * math.sin(2 * math.pi * i / n_pts)) for i in range(n_pts)]


eye_proc_skeptical = build_curved_filled_shape(
    "Eye_Proc_Skeptical", make_half_lid_pts(0.18, 0.055, 0.088, 0.095), mat_amber
)
eye_proc_curious = build_curved_filled_shape(
    "Eye_Proc_Curious", make_full_oval_pts(-0.18, 0.035, 0.078, 0.092), mat_amber
)
pb_r, rb_r = make_crescent_pts(-0.18, 0.155, width=0.088, height=0.038, upward=True)
brow_proc_curious = make_visor_curve("Brow_Proc_Curious", pb_r, mat_amber, bevel=0.018, radii=rb_r)

# 4. TYPING: Joyful Mint Green Arches (^ ^) + Happy Smile (◡)
pt_l, rt_l = make_crescent_pts(-0.18, 0.055, width=0.098, height=0.065, upward=True)
pt_r, rt_r = make_crescent_pts(0.18, 0.055, width=0.098, height=0.065, upward=True)
eye_type_l = make_visor_curve("Eye_Type_L", pt_l, mat_green, bevel=0.025, radii=rt_l)
eye_type_r = make_visor_curve("Eye_Type_R", pt_r, mat_green, bevel=0.025, radii=rt_r)
pm_t, rm_t = make_crescent_pts(0.0, -0.055, width=0.080, height=0.045, upward=False)
mouth_type = make_visor_curve("Mouth_Type", pm_t, mat_green, bevel=0.021, radii=rm_t)


# -------------------------------------------------------------
# 5. STATE-SPECIFIC 3D PROPS
# -------------------------------------------------------------
# A. LISTENING: Translucent Cyan Headphone Arch + 3 Concentric Soundwave Arcs
def make_headband():
    curve_data = bpy.data.curves.new("Prop_HeadbandCurve", type="CURVE")
    curve_data.dimensions = "3D"
    curve_data.bevel_depth = 0.060
    curve_data.bevel_resolution = 6
    curve_data.use_fill_caps = True
    spline = curve_data.splines.new("BEZIER")
    n_pts = 11
    spline.bezier_points.add(n_pts - 1)
    r_arch = 1.15
    for i in range(n_pts):
        ang = math.radians(-8 + (196 * i / (n_pts - 1)))
        x = math.cos(ang) * r_arch
        z = EAR_CENTER_Z + math.sin(ang) * r_arch
        bp = spline.bezier_points[i]
        bp.co = (x, EAR_CENTER_Y, z)
        bp.handle_left_type = "AUTO"
        bp.handle_right_type = "AUTO"
        bp.radius = 0.8 + 0.35 * math.sin(max(0.0, ang))
    obj = bpy.data.objects.new("Prop_Headband", curve_data)
    bpy.context.collection.objects.link(obj)
    obj.data.materials.append(mat_cyan_holo)
    obj.parent = root
    return obj


headband = make_headband()

soundwaves = []
for side in [-1, 1]:
    for r_idx, rad in enumerate([0.44, 0.60, 0.76]):
        curve_data = bpy.data.curves.new(f"WaveCurve_{side}_{r_idx}", type="CURVE")
        curve_data.dimensions = "3D"
        curve_data.bevel_depth = 0.022
        curve_data.bevel_resolution = 4
        curve_data.use_fill_caps = True
        spline = curve_data.splines.new("BEZIER")
        n_pts = 7
        spline.bezier_points.add(n_pts - 1)
        for i in range(n_pts):
            ang = math.radians(-42 + (84 * i / (n_pts - 1)))
            x = side * (1.18 + math.cos(ang) * (rad * 0.48))
            y = EAR_CENTER_Y + 0.18  # Slightly forward so both sides show cleanly in 3/4 view!
            z = EAR_CENTER_Z + math.sin(ang) * rad
            bp = spline.bezier_points[i]
            bp.co = (x, y, z)
            bp.handle_left_type = "AUTO"
            bp.handle_right_type = "AUTO"
            bp.radius = 0.45 + 0.55 * math.cos(ang)
        arc = bpy.data.objects.new(f"Soundwave_{side}_{r_idx}", curve_data)
        bpy.context.collection.objects.link(arc)
        arc.data.materials.append(mat_cyan)
        arc.parent = root
        soundwaves.append(arc)

# B. PROCESSING: Dual Tilted Golden Orbital Rings + Wireframe Nodes + Spark Particles
proc_props = []
orbit_root = bpy.data.objects.new("Proc_OrbitRoot", None)
bpy.context.collection.objects.link(orbit_root)
orbit_root.parent = root
orbit_root.rotation_euler = (math.radians(22), math.radians(-18), 0)
proc_props.append(orbit_root)

for r_idx, (maj_r, tilt) in enumerate([(1.36, 0.0), (1.44, math.radians(14))]):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=maj_r, minor_radius=0.015, major_segments=72, minor_segments=12,
        location=(0, 0, 0.04), rotation=(tilt, 0, 0),
    )
    ring = bpy.context.active_object
    ring.name = f"Proc_OrbitRing_{r_idx}"
    ring.data.materials.append(mat_amber)
    set_smooth_shading(ring)
    ring.parent = orbit_root
    proc_props.append(ring)

proc_nodes = []
for i in range(4):
    ang = i * (math.pi / 2.0) + 0.4
    ox = math.cos(ang) * 1.40
    oy = math.sin(ang) * 1.40
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=0.095, location=(ox, oy, 0.04))
    node = bpy.context.active_object
    node.name = f"Proc_PolyNode_{i}"
    wf = node.modifiers.new("Wireframe", "WIREFRAME")
    wf.thickness = 0.018
    node.data.materials.append(mat_amber)
    node.parent = orbit_root
    proc_nodes.append(node)
    proc_props.append(node)

for i in range(8):
    ang = (i + 0.5) * (math.pi / 4.0)
    rad_p = 1.35 + (i % 2) * 0.14
    bpy.ops.mesh.primitive_uv_sphere_add(
        segments=12, ring_count=8, radius=0.030,
        location=(math.cos(ang) * rad_p, math.sin(ang) * rad_p, 0.04 + ((i % 3) - 1) * 0.06),
    )
    spark = bpy.context.active_object
    spark.name = f"Proc_Spark_{i}"
    spark.data.materials.append(mat_amber)
    spark.parent = orbit_root
    proc_nodes.append(spark)
    proc_props.append(spark)

# C. TYPING: Holographic Translucent Green Laptop/Keyboard + Floating Robotic Paws (Positioned Clear In Front!)
typing_props = []
kb_root = bpy.data.objects.new("Prop_HoloKeyboardRoot", None)
bpy.context.collection.objects.link(kb_root)
# Placed cleanly out in front of the sphere (Y = 1.24, Z = -0.52) so ZERO clipping!
kb_root.location = (0.04, 1.24, -0.52)
kb_root.rotation_euler = (math.radians(-14), 0, math.radians(12))
kb_root.parent = root
typing_props.append(kb_root)

bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0, 0, 0))
kb_deck = bpy.context.active_object
kb_deck.name = "HoloKB_Deck"
kb_deck.scale = (0.88, 0.44, 0.022)
bpy.ops.object.transform_apply(scale=True)
bev_k = kb_deck.modifiers.new("Bevel", "BEVEL")
bev_k.width = 0.02
bev_k.segments = 3
kb_deck.data.materials.append(mat_green_holo)
set_smooth_shading(kb_deck)
kb_deck.parent = kb_root
typing_props.append(kb_deck)

for row in range(3):
    for col in range(7):
        kx = -0.30 + col * 0.10
        ky = -0.11 + row * 0.10
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=(kx, ky, 0.016))
        keycap = bpy.context.active_object
        keycap.name = f"HoloKey_{row}_{col}"
        keycap.scale = (0.072, 0.072, 0.012)
        bpy.ops.object.transform_apply(scale=True)
        keycap.data.materials.append(mat_green)
        keycap.parent = kb_root
        typing_props.append(keycap)

bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0, 0.24, 0.11))
kb_lid = bpy.context.active_object
kb_lid.name = "HoloKB_Lid"
kb_lid.scale = (0.88, 0.014, 0.22)
kb_lid.rotation_euler = (math.radians(22), 0, 0)
bpy.ops.object.transform_apply(scale=True, rotation=True)
bev_l = kb_lid.modifiers.new("Bevel", "BEVEL")
bev_l.width = 0.012
bev_l.segments = 3
kb_lid.data.materials.append(mat_green_holo)
set_smooth_shading(kb_lid)
kb_lid.parent = kb_root
typing_props.append(kb_lid)

# Crisp glowing wireframe rim around holographic keyboard & lid
for rim_name, rim_src in [("HoloKB_DeckRim", kb_deck), ("HoloKB_LidRim", kb_lid)]:
    rim_mesh = rim_src.data.copy()
    rim_obj = bpy.data.objects.new(rim_name, rim_mesh)
    bpy.context.collection.objects.link(rim_obj)
    rim_obj.location = rim_src.location
    rim_obj.rotation_euler = rim_src.rotation_euler
    wf_r = rim_obj.modifiers.new("Wireframe", "WIREFRAME")
    wf_r.thickness = 0.008
    rim_obj.data.materials[0] = mat_green
    rim_obj.parent = kb_root
    typing_props.append(rim_obj)


def make_robot_paw(side_mult):
    paw_pivot = bpy.data.objects.new(f"Paw_Pivot_{side_mult}", None)
    bpy.context.collection.objects.link(paw_pivot)
    paw_pivot.location = (side_mult * 0.24 + 0.04, 1.15, -0.37)
    paw_pivot.parent = root
    typing_props.append(paw_pivot)

    bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=16, radius=1.0, location=(0, 0, 0))
    palm = bpy.context.active_object
    palm.name = f"Paw_Palm_{side_mult}"
    palm.scale = (0.10, 0.12, 0.072)
    bpy.ops.object.transform_apply(scale=True)
    palm.data.materials.append(mat_white)
    set_smooth_shading(palm)
    palm.parent = paw_pivot
    typing_props.append(palm)

    for f_idx, fx in enumerate([-0.048, 0.0, 0.048]):
        bpy.ops.mesh.primitive_uv_sphere_add(
            segments=16, ring_count=12, radius=1.0, location=(fx, 0.092, -0.032)
        )
        finger = bpy.context.active_object
        finger.name = f"Paw_Finger_{side_mult}_{f_idx}"
        finger.scale = (0.024, 0.046, 0.028)
        finger.rotation_euler = (math.radians(35), 0, 0)
        bpy.ops.object.transform_apply(scale=True, rotation=True)
        finger.data.materials.append(mat_slate)
        set_smooth_shading(finger)
        finger.parent = paw_pivot
        typing_props.append(finger)

    return paw_pivot


paw_l = make_robot_paw(-1)
paw_r = make_robot_paw(1)


# -------------------------------------------------------------
# 6. CAMERA & STUDIO 3-POINT LIGHTING (Clean Top-Edge Glass Specular)
# -------------------------------------------------------------
cam_target = bpy.data.objects.new("CamTarget", None)
bpy.context.collection.objects.link(cam_target)
cam_target.location = (0.0, 0.08, -0.02)

# Framed at 3/4 angle so left ear+fin, full center visor, right ear silhouette, and all props/soundwaves fit cleanly
bpy.ops.object.camera_add(location=(1.22, 4.15, 0.42))
cam = bpy.context.active_object
cam.name = "VoxBeauty_Camera"
cam.data.lens = 46
cam.data.sensor_width = 36
scene.camera = cam

direction = cam_target.location - cam.location
cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()

# High overhead-right Key Light so only top curve of glass visor catches crisp highlight (like pet_idle.jpg)
bpy.ops.object.light_add(type="AREA", location=(1.8, 1.6, 3.8))
key = bpy.context.active_object
key.name = "Key_Light"
key.data.energy = 280.0
key.data.size = 2.8
key.data.color = (1.0, 0.99, 0.97)
key.rotation_euler = (Vector((0, 0, 0)) - key.location).to_track_quat("-Z", "Y").to_euler()

# Soft Cool Fill Light from side
bpy.ops.object.light_add(type="AREA", location=(-3.4, 1.8, 1.0))
fill = bpy.context.active_object
fill.name = "Fill_Light"
fill.data.energy = 115.0
fill.data.size = 3.5
fill.data.color = (0.76, 0.90, 1.0)
fill.rotation_euler = (Vector((0, 0, 0)) - fill.location).to_track_quat("-Z", "Y").to_euler()

# Subtle Rim Light from back-top
bpy.ops.object.light_add(type="AREA", location=(-0.5, -3.0, 2.2))
rim = bpy.context.active_object
rim.name = "Rim_Light"
rim.data.energy = 190.0
rim.data.size = 3.0
rim.data.color = (0.25, 0.92, 1.0)
rim.rotation_euler = (Vector((0, 0, 0)) - rim.location).to_track_quat("-Z", "Y").to_euler()


# -------------------------------------------------------------
# 7. STATE VISIBILITY & MOTION ANIMATION
# -------------------------------------------------------------
ALL_IDLE_FACE = [eye_idle_l, eye_idle_r]
ALL_LISTEN_FACE = [eye_listen_l, eye_listen_r, mouth_listen]
ALL_PROC_FACE = [eye_proc_skeptical, eye_proc_curious, brow_proc_curious]
ALL_TYPE_FACE = [eye_type_l, eye_type_r, mouth_type]
ALL_PROPS = [headband] + soundwaves + proc_props + typing_props


def set_visibility(objs, visible):
    for o in objs:
        o.hide_render = not visible
        o.hide_viewport = not visible


def set_ring_glow(mat):
    for obj in headphones:
        if "Ring" in obj.name:
            obj.data.materials[0] = mat


def setup_idle():
    set_ring_glow(mat_cyan)
    set_visibility(ear_winglets, True)
    set_visibility(ALL_IDLE_FACE, True)
    set_visibility(ALL_LISTEN_FACE + ALL_PROC_FACE + ALL_TYPE_FACE + ALL_PROPS, False)


def setup_listen():
    set_ring_glow(mat_cyan)
    set_visibility(ear_winglets, False)
    set_visibility(ALL_LISTEN_FACE + [headband] + soundwaves, True)
    set_visibility(ALL_IDLE_FACE + ALL_PROC_FACE + ALL_TYPE_FACE + proc_props + typing_props, False)


def setup_proc():
    set_ring_glow(mat_amber)
    set_visibility(ear_winglets, True)
    set_visibility(ALL_PROC_FACE + proc_props, True)
    set_visibility(ALL_IDLE_FACE + ALL_LISTEN_FACE + ALL_TYPE_FACE + [headband] + soundwaves + typing_props, False)


def setup_type():
    set_ring_glow(mat_green)
    set_visibility(ear_winglets, True)
    set_visibility(ALL_TYPE_FACE + typing_props, True)
    set_visibility(ALL_IDLE_FACE + ALL_LISTEN_FACE + ALL_PROC_FACE + [headband] + soundwaves + proc_props, False)


def motion_idle(f, total):
    t = (f - 1) / total * 2.0 * math.pi
    root.location = (0, 0, math.sin(t) * 0.06)
    root.rotation_euler = (math.sin(t) * 0.025, 0, math.cos(t) * 0.03)


def motion_listen(f, total):
    t = (f - 1) / total * 2.0 * math.pi
    root.location = (0, 0, 0.03 + math.sin(t) * 0.04)
    root.rotation_euler = (math.radians(-3) + math.sin(t) * 0.02, 0, 0)
    for idx, arc in enumerate(soundwaves):
        phase = (t + idx * 0.9) % (2.0 * math.pi)
        s = 0.88 + (phase / (2.0 * math.pi)) * 0.24
        arc.scale = (s, s, s)


def motion_proc(f, total):
    t = (f - 1) / total * 2.0 * math.pi
    root.location = (0, 0, math.sin(t) * 0.04)
    root.rotation_euler = (0.03, math.sin(t) * 0.04, math.radians(6))
    orbit_root.rotation_euler = (math.radians(22), math.radians(-18), t)
    for node in proc_nodes:
        node.rotation_euler = (t * 2, t, 0)


def motion_type(f, total):
    t = (f - 1) / total * 2.0 * math.pi
    root.location = (0, 0, math.sin(t * 2) * 0.05)
    root.rotation_euler = (math.sin(t * 2) * 0.03, 0, math.sin(t) * 0.02)
    paw_l.location = (-0.20, 1.15 + math.sin(t * 4) * 0.025, -0.37 + max(0.0, math.cos(t * 4)) * 0.055)
    paw_r.location = (0.28, 1.15 - math.sin(t * 4) * 0.025, -0.37 + max(0.0, -math.cos(t * 4)) * 0.055)


def render_state_loop(state_name, setup_fn, motion_fn):
    print(f"--> Rendering Master 3D Loop: {state_name}...")
    setup_fn()
    out_dir = os.path.join(ANIM_DIR, state_name)
    total_frames = 12
    for f in range(1, total_frames + 1):
        scene.frame_set(f)
        motion_fn(f, total_frames)
        scene.render.filepath = os.path.join(out_dir, f"frame_{f-1:02d}.png")
        bpy.ops.render.render(write_still=True)


# -------------------------------------------------------------
# 8. EXECUTION: PREVIEW OR FULL PRODUCTION RENDER
# -------------------------------------------------------------
STATES = [
    ("idle", setup_idle, motion_idle),
    ("listening", setup_listen, motion_listen),
    ("processing", setup_proc, motion_proc),
    ("typing", setup_type, motion_type),
]

if PREVIEW_ONLY:
    for name, s_fn, m_fn in STATES:
        s_fn()
        m_fn(1, 12)
        scene.render.filepath = os.path.join(OUTPUT_DIR, f"preview_{name}.png")
        bpy.ops.render.render(write_still=True)
    print("--> All 4 preview beauty shots rendered!")
else:
    setup_idle()
    motion_idle(1, 12)
    scene.render.filepath = os.path.join(OUTPUT_DIR, "master_beauty_shot.png")
    bpy.ops.render.render(write_still=True)

    for name, s_fn, m_fn in STATES:
        render_state_loop(name, s_fn, m_fn)

    setup_idle()
    motion_idle(1, 12)

    for screen in bpy.data.screens:
        for area in screen.areas:
            if area.type == "VIEW_3D":
                for space in area.spaces:
                    if space.type == "VIEW_3D":
                        space.shading.type = "MATERIAL"

    bpy.ops.wm.save_as_mainfile(filepath=BLEND_PATH)
    print(f"--> Saved Master Blender Project: {BLEND_PATH}")

    try:
        bpy.ops.export_scene.gltf(
            filepath=GLB_PATH,
            export_format="GLB",
            use_selection=False,
            export_apply=True,
            export_yup=True,
        )
        print(f"--> Exported Master GLB 3D Model: {GLB_PATH}")
    except Exception as e:
        print(f"Notice: glTF export note: {e}")

    print("=== VoxPet Master 3D Generation Complete! ===")
