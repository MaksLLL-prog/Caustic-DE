#version 300 es
precision highp float;

in vec2 v_uv;
uniform float u_time;
uniform vec2 u_resolution;
uniform vec3 u_accent;
uniform float u_light_mix;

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
    return clamp(pow(abs(c), 7.5), 0.0, 1.0);
}

void main() {
    vec2 aspect = vec2(u_resolution.x / max(u_resolution.y, 1.0), 1.0);
    vec2 uv = (v_uv - 0.5) * aspect * 0.65 + 0.5;
    float t = u_time * 0.34;
    float caustics = clamp(
        caustic_layer(uv + vec2(0.0, t * 0.04), t) * 0.68
        + caustic_layer(uv * 1.32 - vec2(t * 0.03, 0.18), t * 0.85 + 2.1) * 0.45,
        0.0,
        1.0
    );
    float radial = 1.0 - smoothstep(0.15, 0.95, length((v_uv - vec2(0.52, 0.44)) * aspect));
    vec3 dark_col = mix(vec3(0.028, 0.038, 0.062), u_accent * 0.14 + vec3(0.03, 0.05, 0.09), radial)
        + (u_accent * (caustics * 0.48) + vec3(0.75, 0.92, 1.0) * (pow(caustics, 2.2) * 0.28))
        * (0.42 + 0.58 * radial);
    vec3 light_col = mix(vec3(0.91, 0.945, 0.985), u_accent * 0.25 + vec3(0.84, 0.91, 0.98), radial * 0.55)
        + mix(u_accent, vec3(1.0), 0.45) * (caustics * 0.24);
    frag_color = vec4(mix(dark_col, light_col, u_light_mix), 1.0);
}
