#version 300 es
precision highp float;

#include "picture.glsl"

uniform vec4 dabsArea;
uniform sampler2D dabs;
uniform sampler2D relief;
uniform sampler2D specks;
uniform sampler2D noise;

in vec2 vPoint;
out vec4 fragment;

vec2 dabsAt(vec2 world) {
    return (vec2(world.x, viewSize.y - world.y) - dabsArea.xy) / dabsArea.zw;
}

void main() {
    vec2 world = vPoint;
    vec2 uv = topDown(world);
    vec4 here = textureLod(relief, uv, 0.0);
    vec2 holdNear = here.ba;
    if (holdNear.g <= range.z) {
        fragment = vec4(0.0);
        return;
    }
    float near = clamp((holdNear.g - range.x) / max(range.y - range.x, 0.01), 0.0, 1.0);
    vec2 dabsUV = dabsAt(world);
    bool inDabs = all(greaterThanEqual(dabsUV, vec2(0.0))) && all(lessThanEqual(dabsUV, vec2(1.0)));
    float amount = min((inDabs ? texture(dabs, dabsUV).r : 0.0) + level, 1.5) * mix(0.6, 1.0, near);
    float top = here.g;
    float lightness = textureLod(relief, uv, 1.0).r;
    float holds = max(holdNear.r, top * 0.9);
    float snow = amount * holds;
    float around = textureLod(relief, uv, 4.0).r;
    float under = textureLod(relief, topDown(world - vec2(0.0, 2.5)), 0.0).r;
    float shelf = clamp((here.r - under) / (around + 0.1) * 5.0 - 0.4, 0.0, 1.0) * smoothstep(0.012, 0.04, here.r - under);
    float speck = inDabs ? texture(specks, dabsUV).r : 0.0;
    float landed = clamp(max(shelf, max(holdNear.r, 0.45)) * speck * 1.6 - 0.1, 0.0, 1.0) * 0.75;
    float frost = max(clamp(shelf * amount * 1.6 * smoothstep(0.2, 0.6, level) - 0.25, 0.0, 1.0) * 0.7, landed);
    if (snow < 0.005) {
        fragment = vec4(0.0, frost, 0.0, 1.0);
        return;
    }
    float grain = 0.6 * texture(noise, mat2(0.8, 0.6, -0.6, 0.8) * world * (0.16 / 32.0)).r + 0.4 * texture(noise, world * (0.05 / 32.0)).r;
    float fine = here.r - textureLod(relief, uv, 2.0).r;
    float threshold = 0.55 - (lightness - around) * 2.2 + (grain - 0.5) * 0.45 + max(0.0, 0.28 - around) * 0.8 - top * 0.7
        + (1.0 - smoothstep(0.0, 0.45, near)) * 0.45 - clamp(fine / (around + 0.1), -0.5, 0.5) * 0.7;
    float cover = smoothstep(threshold - 0.12, threshold + 0.06, snow * 1.25);
    float thick = cover * mix(0.25, 1.0, near) * mix(0.55, 1.0, holds);
    float dust = smoothstep(0.35, 1.0, snow * 1.25 / max(threshold, 0.1)) * clamp(fine * 14.0, 0.0, 1.0) * holdNear.r * 0.22;
    fragment = vec4(thick, max(dust, frost) * (1.0 - cover), cover, 1.0);
}
