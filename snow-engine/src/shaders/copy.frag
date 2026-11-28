#version 300 es
precision highp float;

uniform vec2 viewSize;
uniform sampler2D drawn;

in vec2 vPoint;
out vec4 fragment;

void main() {
    fragment = texture(drawn, vPoint / viewSize);
}
