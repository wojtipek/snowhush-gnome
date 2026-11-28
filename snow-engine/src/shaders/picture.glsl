uniform vec2 viewSize;
uniform float scale;
uniform float level;
uniform vec4 range;
uniform float thickest;
uniform float veil;
uniform vec4 haze;

vec2 topDown(vec2 world) {
    return vec2(world.x / viewSize.x, 1.0 - world.y / viewSize.y);
}

float veiled(float near) {
    return veil * pow(1.0 - near, 1.6);
}

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

vec3 hazed(vec3 color, vec3 tint, float near) {
    return mix(color, tint * 0.92, pow(1.0 - near, 1.5) * 0.45);
}
