#version 300 es
precision highp float;

in vec2 v_pixel_pos;
uniform vec2 u_size;          // окно + рамка с каждой стороны
uniform float u_border_width;
uniform float u_radius;       // радиус скругления самого окна
uniform vec4 u_color;

out vec4 frag_color;

float rounded_box_sdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 p = v_pixel_pos - u_size * 0.5;
    // Внутренний край совпадает со скруглённым контуром окна, внешний — на ширину рамки дальше.
    float outer = rounded_box_sdf(p, u_size * 0.5, u_radius + u_border_width);
    float inner = rounded_box_sdf(p, u_size * 0.5 - vec2(u_border_width), u_radius);
    float mask = (1.0 - smoothstep(-0.5, 0.5, outer)) * smoothstep(-0.5, 0.5, inner);
    if (mask <= 0.001) discard;
    frag_color = vec4(u_color.rgb, u_color.a * mask);
}
