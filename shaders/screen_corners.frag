#version 300 es
precision highp float;

in vec2 v_uv;
uniform vec2 u_resolution;
uniform float u_radius;

out vec4 frag_color;

// Чёрная маска вне скруглённого прямоугольника экрана — как у физического дисплея.
void main() {
    vec2 p = v_uv * u_resolution;
    vec2 half_size = u_resolution * 0.5;
    vec2 q = abs(p - half_size) - half_size + vec2(u_radius);
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - u_radius;
    float a = smoothstep(-0.5, 0.5, d);
    if (a <= 0.001) discard;
    frag_color = vec4(0.0, 0.0, 0.0, a);
}
