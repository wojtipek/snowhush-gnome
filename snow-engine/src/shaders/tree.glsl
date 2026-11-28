uniform float time;
uniform vec4 light;
uniform vec4 shadowTint;
uniform int bulbCount;
uniform vec4 bulbs[92];
uniform vec4 panel;

float saturate(float x) {
    return clamp(x, 0.0, 1.0);
}

float treeHash(float n) {
    return fract(sin(n) * 43758.5453);
}

float treeNoise(float x) {
    float i = floor(x);
    float f = fract(x);
    return mix(treeHash(i), treeHash(i + 1.0), f * f * (3.0 - 2.0 * f));
}

float boughProfile(float s) {
    float rise = saturate(s / 0.25);
    return 0.25 + 0.75 * rise * rise * (3.0 - 2.0 * rise) * pow(max(1.0 - s, 0.0), 0.7);
}

vec3 garlandLight(vec2 p, float reach) {
    vec3 sum = vec3(0.0);
    for (int k = 0; k < bulbCount; k++) {
        vec4 place = bulbs[2 * k];
        vec4 tone = bulbs[2 * k + 1];
        vec2 d = p - place.xy;
        float fall = exp(-dot(d, d) / (reach * reach));
        sum += tone.rgb * (tone.w * fall * (place.w > 0.5 ? 1.0 : 0.4));
    }
    return sum;
}

float segmentDistance(vec2 p, vec2 a, vec2 b) {
    vec2 ab = b - a;
    float t = saturate(dot(p - a, ab) / max(dot(ab, ab), 1e-4));
    return length(p - (a + ab * t));
}

bool behindPanel(vec2 world) {
    return world.x >= panel.x && world.x <= panel.z && world.y >= panel.y && world.y <= panel.w;
}

uniform vec4 masks[32];
uniform int maskCount;

bool masked(vec2 point) {
    for (int k = 0; k < 32; k++) {
        if (k >= maskCount) break;
        vec4 m = masks[k];
        if (point.x >= m.x && point.x < m.z && point.y >= m.y && point.y < m.w) return true;
    }
    return false;
}
