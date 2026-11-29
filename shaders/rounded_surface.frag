#version 300 es
precision highp float;

in vec2 v_uv;
in vec2 v_pixel_pos;

uniform sampler2D u_tex;
uniform vec2 u_size;
uniform float u_radius;
uniform float u_border_width;
uniform float u_specular;
uniform vec4 u_border_color;

out vec4 frag_color;

float rounded_box_sdf(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    vec2 half_size = u_size * 0.5;
    vec2 centered = v_pixel_pos - half_size;
    float dist = rounded_box_sdf(centered, half_size, u_radius);

    float alpha = 1.0 - smoothstep(-0.75, 0.75, dist);
    if (alpha <= 0.001) discard;

    vec4 base = texture(u_tex, v_uv);

    float border_mask = smoothstep(-u_border_width - 0.75, -u_border_width + 0.5, dist);
    // Высота блика задана в пикселях (через радиус), а не долей высоты окна:
    // иначе у высоких окон блик растягивался на пол-окна.
    float rim_height = max(u_radius * 1.5, 1.0);
    float top_rim = pow(clamp(1.0 - v_pixel_pos.y / rim_height, 0.0, 1.0), 2.2) * u_specular;
    vec3 rim_color = vec3(0.56, 0.85, 1.0) * top_rim;

    vec3 composed = mix(base.rgb + rim_color, u_border_color.rgb, border_mask * u_border_color.a);
    frag_color = vec4(composed, base.a * alpha);
}
