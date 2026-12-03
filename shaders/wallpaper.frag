#version 300 es
precision highp float;

in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_resolution;   // экран, px
uniform vec2 u_tex_size;     // картинка, px
uniform vec4 u_mask_rect;
uniform vec4 u_mask_radii;
uniform float u_fade_alpha;  // >0: заливка прямоугольника u_mask_rect с этой непрозрачностью (проявление окон)

out vec4 frag_color;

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
    // «cover»: картинка заполняет экран без растяжения, лишнее обрезается по центру.
    float s = max(u_resolution.x / u_tex_size.x, u_resolution.y / u_tex_size.y);
    vec2 shown = u_resolution / (u_tex_size * s);   // доля текстуры в кадре
    vec2 uv = (v_uv - 0.5) * shown + 0.5;
    frag_color = vec4(texture(u_tex, uv).rgb, cap);
}
