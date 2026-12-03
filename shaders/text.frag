#version 300 es
precision highp float;

in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec4 u_color;

out vec4 frag_color;

void main() {
    float a = texture(u_tex, v_uv).a * u_color.a;
    if (a <= 0.003) discard;
    frag_color = vec4(u_color.rgb, a);
}
