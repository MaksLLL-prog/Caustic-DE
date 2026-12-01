#version 300 es
precision highp float;

in vec2 v_pixel_pos;
uniform vec2 u_size;          // ширина окна x высота заголовка (пиксели)
uniform float u_radius;       // скругление верхних углов
uniform float u_active;       // 1 — окно в фокусе
uniform float u_hover_close;  // 1 — указатель на кнопке закрытия
uniform float u_light;        // 1 — светлая тема
uniform float u_scale;        // масштаб экрана
uniform vec3 u_accent;

out vec4 frag_color;

void main() {
    vec2 p = v_pixel_pos;
    float h = u_size.y;

    // Форма: прямоугольник со скруглёнными верхними углами (нижняя часть продлена и обрезается).
    vec2 half_box = vec2(u_size.x * 0.5, (h + u_radius) * 0.5);
    vec2 q = abs(p - half_box) - half_box + vec2(u_radius);
    float d = min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - u_radius;
    float shape = 1.0 - smoothstep(-0.5, 0.5, d);
    if (shape <= 0.001) discard;

    vec3 dark_bg = mix(vec3(0.055, 0.075, 0.12), vec3(0.085, 0.112, 0.17), u_active);
    vec3 light_bg = mix(vec3(0.90, 0.92, 0.95), vec3(0.97, 0.98, 1.0), u_active);
    vec3 bg = mix(dark_bg, light_bg, u_light);
    vec3 fg = mix(vec3(0.90, 0.93, 0.95), vec3(0.06, 0.09, 0.165), u_light);
    vec3 col = bg;

    // Тонкий разделитель с телом окна и акцентная линия у активного окна.
    float sep = smoothstep(h - 1.5 * u_scale, h - 0.5 * u_scale, p.y);
    col = mix(col, fg, sep * 0.14);
    float top_line = (1.0 - smoothstep(1.0 * u_scale, 2.2 * u_scale, p.y)) * u_active;
    col = mix(col, u_accent, top_line * 0.85);

    // Кнопка закрытия справа: при наведении красный круг.
    float rb = 0.30 * h;
    vec2 cc = vec2(u_size.x - h * 0.5 - 4.0 * u_scale, h * 0.5);
    vec2 qq = p - cc;
    float disc = 1.0 - smoothstep(-0.5, 0.5, length(qq) - rb);
    col = mix(col, vec3(0.93, 0.33, 0.33), disc * u_hover_close * 0.95);

    // Крестик
    float k = rb * 0.5;
    float line = min(abs(qq.x - qq.y), abs(qq.x + qq.y)) * 0.70710678;
    float inside = step(max(abs(qq.x), abs(qq.y)), k);
    float glyph = (1.0 - smoothstep(0.6 * u_scale, 1.3 * u_scale, line)) * inside;
    vec3 glyph_col = mix(fg, vec3(1.0), u_hover_close);
    col = mix(col, glyph_col, glyph * mix(0.7, 1.0, u_hover_close));

    float alpha = mix(0.95, 0.98, u_active) * shape;
    frag_color = vec4(col, alpha);
}
