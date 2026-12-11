#include <metal_stdlib>
#include <SwiftUI/SwiftUI_Metal.h>
using namespace metal;

// Liquid shapes for Epos (PLAN §4.5): rounded rectangles and circles merged
// with a smooth minimum, so shapes that come close grow a liquid neck and
// pull apart like droplets.

static float roundRect(float2 p, float2 c, float2 h, float r) {
    float2 q = abs(p - c) - h + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

static float smoothMin(float a, float b, float k) {
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

/// `shapes` holds 5 floats per shape: centre x, y, half width, half height,
/// corner radius (points). `k` is the merge distance in points.
[[ stitchable ]] half4 droplets(float2 position, half4 color,
                                device const float *shapes, int count,
                                half4 fill, half4 shade, half4 shadow, float k) {
    int n = count / 5;
    float d = 1e5;
    float s = 1e5;
    float2 drop = float2(0.0, 7.0);
    for (int i = 0; i < n; i++) {
        float2 c = float2(shapes[5 * i], shapes[5 * i + 1]);
        float2 h = max(float2(shapes[5 * i + 2], shapes[5 * i + 3]), float2(0.5));
        float r = min(shapes[5 * i + 4], min(h.x, h.y));
        d = smoothMin(d, roundRect(position, c, h, r), k);
        s = smoothMin(s, roundRect(position - drop, c, h, r), k);
    }
    // Soft shadow under the liquid.
    half4 under = shadow * half(1.0 - smoothstep(-6.0, 22.0, s));
    float a = clamp(0.5 - d, 0.0, 1.0);
    // Deeper inside, the fill brightens: a lens-like surface.
    float depth = clamp(-d / 30.0, 0.0, 1.0);
    half4 body = mix(shade, fill, half(depth));
    return body * half(a) + under * half(1.0 - a);
}
