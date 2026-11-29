#version 300 es
precision highp float;

in vec2 v_pixel_pos;
uniform vec2 u_size;
uniform float u_radius;
uniform float u_elevation;

out vec4 frag_color;

float rounded_box_sdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 half_size = max(u_size * 0.5 - vec2(u_elevation), vec2(1.0));
    float dist = rounded_box_sdf(v_pixel_pos - u_size * 0.5, half_size, u_radius);
    float shadow = 1.0 - smoothstep(0.0, max(u_elevation, 1.0), max(dist, 0.0));
    frag_color = vec4(0.02, 0.03, 0.05, pow(shadow, 2.2) * 0.58);
}
