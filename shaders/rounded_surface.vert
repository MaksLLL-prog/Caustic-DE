#version 300 es
precision highp float;

layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec2 a_uv;

uniform mat4 u_projection;
uniform vec2 u_size;

out vec2 v_uv;
out vec2 v_pixel_pos;

void main() {
    v_uv = a_uv;
    v_pixel_pos = a_uv * u_size;
    gl_Position = u_projection * vec4(a_pos, 0.0, 1.0);
}
