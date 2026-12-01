#version 300 es
precision highp float;

in vec2 v_pixel_pos;
uniform vec2 u_size;          // карточка окна + рамка с каждой стороны
uniform float u_border_width;
uniform vec4 u_radii;         // радиусы скругления карточки: tl, tr, br, bl
uniform vec4 u_color;

out vec4 frag_color;

// y направлена вниз: p.y < 0 — верхняя половина
float rounded_box_sdf(vec2 p, vec2 b, vec4 radii) {
    float r = p.x < 0.0 ? (p.y < 0.0 ? radii.x : radii.w) : (p.y < 0.0 ? radii.y : radii.z);
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 p = v_pixel_pos - u_size * 0.5;
    // Внутренний край — контур окна, внешний — на ширину рамки дальше (у прямых углов тоже прямой).
    vec4 outer_radii = vec4(
        u_radii.x > 0.0 ? u_radii.x + u_border_width : 0.0,
        u_radii.y > 0.0 ? u_radii.y + u_border_width : 0.0,
        u_radii.z > 0.0 ? u_radii.z + u_border_width : 0.0,
        u_radii.w > 0.0 ? u_radii.w + u_border_width : 0.0);
    float outer = rounded_box_sdf(p, u_size * 0.5, outer_radii);
    float inner = rounded_box_sdf(p, u_size * 0.5 - vec2(u_border_width), u_radii);
    float mask = (1.0 - smoothstep(-0.5, 0.5, outer)) * smoothstep(-0.5, 0.5, inner);
    if (mask <= 0.001) discard;
    frag_color = vec4(u_color.rgb, u_color.a * mask);
}
