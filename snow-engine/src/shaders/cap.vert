#version 300 es
precision highp float;

uniform vec2 viewSize;
uniform float left;
uniform float columnWidth;
uniform float thickness;

layout(location = 0) in vec4 column;

out vec2 vPoint;
out vec4 vLie;

void main() {
    float mountain = step(8.0, column.w);
    float sunk = column.w - 8.0 * mountain;
    float thick = thickness * column.z;
    float surface = max(column.x + 0.35 * thick, column.y + thick);
    float foot = column.x - sunk;
    float y = (gl_VertexID & 1) == 1 ? surface + 1.0 : foot;
    vec2 p = vec2(left + (float(gl_VertexID >> 1) + 0.5) * columnWidth, y);
    gl_Position = vec4(p / viewSize * 2.0 - 1.0, 0.0, 1.0);
    vPoint = p;
    vLie = vec4(y - surface, (y - foot) / sunk, thick, mountain);
}
