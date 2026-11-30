#version 300 es
precision highp float;

in vec2 v_pixel_pos;
uniform vec2 u_size;
uniform float u_radius;
uniform float u_elevation;
uniform vec2 u_origin;       // левый верхний угол квадра тени в пикселях экрана
uniform vec4 u_mask_rect;
uniform float u_mask_radius; // 0 — обычная тень

out vec4 frag_color;

float rounded_box_sdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}


// Покрытие «угловой заплатки»: 1 — пиксель внутри прямоугольника окна, в угловом квадрате
// и снаружи скруглённого контура (его нужно закрыть фоном), 0 — остальное.
float corner_cap_coverage(vec2 px, vec4 rect, float radius) {
    vec2 rel = px - rect.xy;
    vec2 edge = min(rel, rect.zw - rel);
    if (edge.x < 0.0 || edge.y < 0.0 || edge.x > radius + 1.0 || edge.y > radius + 1.0) return 0.0;
    vec2 c = rect.xy + rect.zw * 0.5;
    vec2 q = abs(px - c) - rect.zw * 0.5 + vec2(radius);
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - radius;
    return smoothstep(-0.5, 0.5, d);
}

void main() {
    float cap = 1.0;
    if (u_mask_radius > 0.0) {
        cap = corner_cap_coverage(v_pixel_pos + u_origin, u_mask_rect, u_mask_radius);
        if (cap <= 0.001) discard;
    }
    vec2 half_size = max(u_size * 0.5 - vec2(u_elevation), vec2(1.0));
    float dist = rounded_box_sdf(v_pixel_pos - u_size * 0.5, half_size, u_radius);
    float shadow = 1.0 - smoothstep(0.0, max(u_elevation, 1.0), max(dist, 0.0));
    frag_color = vec4(0.02, 0.03, 0.05, pow(shadow, 2.2) * 0.58 * cap);
}
