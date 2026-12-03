#version 300 es
precision highp float;

in vec2 v_pixel_pos;
uniform vec2 u_size;
uniform float u_radius;
uniform float u_elevation;
uniform vec2 u_origin;       // левый верхний угол квадра тени в пикселях экрана
uniform vec4 u_mask_rect;
uniform vec4 u_mask_radii;  // tl, tr, br, bl; все 0 — обычная тень

out vec4 frag_color;

float rounded_box_sdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}


// Покрытие «угловой заплатки»: пиксель внутри прямоугольника окна, в угловом квадрате
// и снаружи скруглённого контура (его нужно закрыть фоном). Радиусы: tl, tr, br, bl.
float corner_cap_coverage(vec2 px, vec4 rect, vec4 radii) {
    vec2 half_size = rect.zw * 0.5;
    vec2 p = px - (rect.xy + half_size);
    float r = p.x < 0.0 ? (p.y < 0.0 ? radii.x : radii.w) : (p.y < 0.0 ? radii.y : radii.z);
    if (r <= 0.0) return 0.0;
    vec2 q = abs(p) - half_size + vec2(r);
    if (q.x < -1.0 || q.y < -1.0 || abs(p.x) > half_size.x + 1.0 || abs(p.y) > half_size.y + 1.0) return 0.0;
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
    // заплатка чуть заходит под рамку, чтобы не оставалось светлой каймы клиента
    return smoothstep(-1.25, -0.25, d);
}

void main() {
    float cap = 1.0;
    if (any(greaterThan(u_mask_radii, vec4(0.0)))) {
        cap = corner_cap_coverage(v_pixel_pos + u_origin, u_mask_rect, u_mask_radii);
        if (cap <= 0.001) discard;
    }
    vec2 half_size = max(u_size * 0.5 - vec2(u_elevation), vec2(1.0));
    float dist = rounded_box_sdf(v_pixel_pos - u_size * 0.5, half_size, u_radius);
    float shadow = 1.0 - smoothstep(0.0, max(u_elevation, 1.0), max(dist, 0.0));
    frag_color = vec4(0.02, 0.03, 0.05, pow(shadow, 2.2) * 0.58 * cap);
}
