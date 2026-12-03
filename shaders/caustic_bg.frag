#version 300 es
precision highp float;

in vec2 v_uv;
uniform float u_time;
uniform vec2 u_resolution;
uniform vec3 u_accent;
uniform float u_light_mix;
uniform float u_intensity;
uniform vec4 u_mask_rect;   // x, y, w, h окна в пикселях (режим угловой заплатки)
uniform vec4 u_mask_radii;
uniform float u_fade_alpha;  // >0: заливка прямоугольника u_mask_rect с этой непрозрачностью (проявление окон)  // tl, tr, br, bl; все 0 — обычный фон на весь экран

out vec4 frag_color;

float caustic_layer(vec2 uv, float t) {
    vec2 p = mod(uv * 6.2831853, 6.2831853) - 250.0;
    vec2 i = p;
    float c = 1.0;
    float inten = 0.005;
    for (int n = 0; n < 4; n++) {
        float fn = float(n + 1);
        float time = t * (1.0 - (3.2 / fn));
        i = p + vec2(
            cos(time - i.x) + sin(time + i.y),
            sin(time - i.y) + cos(time + i.x)
        );
        c += 1.0 / length(vec2(
            p.x / (sin(i.x + time) / inten),
            p.y / (cos(i.y + time) / inten)
        ));
    }
    c /= 4.0;
    c = 1.17 - pow(c, 1.4);
    return clamp(pow(abs(c), 10.0), 0.0, 1.0);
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

// Треугольный шум ±1 LSB: убирает ступени (banding) на тёмном градиенте.
float dither(vec2 p) {
    vec2 q = fract(p * vec2(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    float a = fract((q.x + q.y) * q.x);
    float b = fract((q.x + q.y) * q.y + 0.5);
    return (a + b - 1.0) / 255.0;
}

void main() {
    float cap = 1.0;
    if (u_fade_alpha > 0.0) {
        vec2 hs = u_mask_rect.zw * 0.5;
        vec2 pp = v_uv * u_resolution - (u_mask_rect.xy + hs);
        float rr = u_mask_radii.x;
        vec2 qq = abs(pp) - hs + vec2(rr);
        float dd = min(max(qq.x, qq.y), 0.0) + length(max(qq, 0.0)) - rr;
        cap = (1.0 - smoothstep(-0.5, 0.5, dd)) * u_fade_alpha;
        if (cap <= 0.001) discard;
    } else if (any(greaterThan(u_mask_radii, vec4(0.0)))) {
        cap = corner_cap_coverage(v_uv * u_resolution, u_mask_rect, u_mask_radii);
        if (cap <= 0.001) discard;
    }
    vec2 aspect = vec2(u_resolution.x / max(u_resolution.y, 1.0), 1.0);
    vec2 uv = (v_uv - 0.5) * aspect * 0.65 + 0.5;
    float t = u_time * 0.34;
    float caustics = clamp(
        caustic_layer(uv + vec2(0.0, t * 0.04), t) * 1.0
        + caustic_layer(uv * 1.32 - vec2(t * 0.03, 0.18), t * 0.85 + 2.1) * 0.65,
        0.0,
        1.0
    );
    caustics *= u_intensity;
    float radial = 1.0 - smoothstep(0.25, 1.45, length((v_uv - vec2(0.52, 0.44)) * aspect));
    vec3 dark_col = mix(vec3(0.045, 0.062, 0.098), u_accent * 0.14 + vec3(0.03, 0.05, 0.09), radial)
        + (u_accent * (caustics * 0.48) + vec3(0.75, 0.92, 1.0) * (pow(caustics, 2.2) * 0.28))
        * (0.68 + 0.32 * radial);
    // Светлая тема: голубая «вода» с белыми бликами каустики (а не выбеленный экран).
    vec3 light_col = mix(vec3(0.70, 0.83, 0.94), u_accent * 0.20 + vec3(0.60, 0.77, 0.93), radial * 0.60)
        + vec3(1.0) * (caustics * 0.34 + pow(caustics, 2.0) * 0.18);
    vec3 col = mix(dark_col, light_col, u_light_mix);
    col += dither(v_uv * u_resolution);
    frag_color = vec4(clamp(col, 0.0, 1.0), cap);
}
