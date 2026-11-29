#version 300 es
precision mediump float;

in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_halfpixel;
uniform float u_offset;

out vec4 frag_color;

void main() {
    vec4 sum = texture(u_tex, v_uv + vec2(-u_halfpixel.x * 2.0, 0.0) * u_offset);
    sum += texture(u_tex, v_uv + vec2(-u_halfpixel.x, u_halfpixel.y) * u_offset) * 2.0;
    sum += texture(u_tex, v_uv + vec2(0.0, u_halfpixel.y * 2.0) * u_offset);
    sum += texture(u_tex, v_uv + vec2(u_halfpixel.x, u_halfpixel.y) * u_offset) * 2.0;
    sum += texture(u_tex, v_uv + vec2(u_halfpixel.x * 2.0, 0.0) * u_offset);
    sum += texture(u_tex, v_uv + vec2(u_halfpixel.x, -u_halfpixel.y) * u_offset) * 2.0;
    sum += texture(u_tex, v_uv + vec2(0.0, -u_halfpixel.y * 2.0) * u_offset);
    sum += texture(u_tex, v_uv + vec2(-u_halfpixel.x, -u_halfpixel.y) * u_offset) * 2.0;
    frag_color = sum / 12.0;
}
