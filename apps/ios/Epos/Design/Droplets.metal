#include <metal_stdlib>
#include <SwiftUI/SwiftUI_Metal.h>
using namespace metal;

// Glass bubbles for Epos (PLAN §4.2, §4.5).
//
// Shapes are rounded rectangles and circles with a firm outline: a faint
// travelling warp lets them breathe when excited, and two that touch meet
// with a short neck rather than pooling. Each is lit as a bubble: a clear
// centre with soft lens shading toward the edge, a thin film at the rim
// whose tint drifts around it (aether blue, violet, a touch of pink), a
// crescent highlight inside the upper-left edge with a faint glint
// opposite, a hairline edge, and a small glow while the learner types.

#define STRIDE 8  // cx, cy, half w, half h, radius, wobble, glow, seed

static float roundRect(float2 p, float2 c, float2 h, float r) {
    float2 q = abs(p - c) - h + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

static float smoothMin(float a, float b, float k) {
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

struct Scene {
    float d;
    float glow;
};

static Scene scene(float2 p, device const float *s, int n, float k, float t) {
    float d = 1e5;
    float gw = 0.0;
    float gs = 1e-4;
    for (int i = 0; i < n; i++) {
        device const float *b = s + STRIDE * i;
        float2 c = float2(b[0], b[1]);
        float2 h = max(float2(b[2], b[3]), float2(0.5));
        // Large shapes round off further, toward a bubble's outline.
        float r = min(max(b[4], min(h.x, h.y) * 0.45), min(h.x, h.y));
        float wob = b[5];
        float seed = b[7];
        // Domain warp: two octaves of travelling waves, different per shape.
        float2 w = float2(
            sin(p.y * 0.021 + t * 1.3 + seed) + 0.5 * sin(p.y * 0.047 - t * 1.9 + seed * 1.7),
            cos(p.x * 0.019 - t * 1.1 + seed * 0.7) + 0.5 * cos(p.x * 0.043 + t * 1.7 + seed * 2.3));
        float di = roundRect(p + w * wob, c, h, r);
        d = smoothMin(d, di, k);
        float wt = exp(-max(di, 0.0) / 26.0);
        gw += wt * b[6];
        gs += wt;
    }
    Scene sc;
    sc.d = d;
    sc.glow = gw / gs;
    return sc;
}

/// `shapes`: STRIDE floats per shape. `k`: merge distance (pt). `t`: time (s).
/// `width`: canvas width, for the accent gradient.
[[ stitchable ]] half4 droplets(float2 p, half4 color,
                                device const float *shapes, int count,
                                half4 fill, half4 shade, half4 tintA, half4 tintB,
                                half4 shadow, float k, float t, float width) {
    int n = count / STRIDE;
    Scene sc = scene(p, shapes, n, k, t);
    float d = sc.d;
    float glow = sc.glow;
    float3 tint = mix(float3(tintA.rgb), float3(tintB.rgb), clamp(p.x / max(width, 1.0), 0.0, 1.0));

    // Outside: a small soft shadow below, a faint halo around excited shapes.
    // (Far from every shape there is no shadow or halo to draw.)
    float sd = d < 30.0 ? scene(p - float2(0.0, 5.0), shapes, n, k, t).d : 1e5;
    float shadowA = float(shadow.a) * 0.8 * (1.0 - smoothstep(-6.0, 18.0, sd));
    float haloA = glow * 0.25 * exp(-max(d, 0.0) / 10.0);
    float3 outside = float3(shadow.rgb) * shadowA + tint * haloA;
    float outsideA = shadowA + haloA;

    float a = clamp(0.5 - d, 0.0, 1.0);
    if (a <= 0.0) {
        return half4(half3(outside), half(min(outsideA, 1.0)));
    }

    // Surface normal from the distance field (outward in the plane).
    float e = 1.5;
    float gx = scene(p + float2(e, 0.0), shapes, n, k, t).d - d;
    float gy = scene(p + float2(0.0, e), shapes, n, k, t).d - d;
    float2 g = normalize(float2(gx, gy) + 1e-5);

    float inside = -d;
    float facing = dot(g, normalize(float2(-0.55, -0.83)));  // toward the light
    float side = dot(g, normalize(float2(0.83, -0.55)));     // along the edge

    // Clear centre, with lens shading toward the edge.
    float lens = pow(1.0 - smoothstep(0.0, 34.0, inside), 1.5) * 0.55;
    float3 col = mix(float3(fill.rgb) * 0.2 + 0.8 * float3(0.988, 0.99, 0.997), float3(shade.rgb), lens);
    // Thin film at the rim: its tint drifts around the edge.
    float hue = 0.5 + 0.5 * sin(side * 2.2 + facing * 1.3 + t * 0.4);
    float3 film = mix(tint, float3(1.0, 0.72, 0.85), hue * 0.55);
    float rim = 1.0 - smoothstep(0.0, 9.0, inside);
    col = mix(col, film, pow(rim, 1.6) * (0.55 + 0.3 * glow));
    // Crescent highlight inside the lit edge, and a faint glint opposite.
    float band = smoothstep(3.0, 6.0, inside) * (1.0 - smoothstep(12.0, 22.0, inside));
    col = mix(col, float3(1.0), clamp(band * smoothstep(0.5, 0.93, facing) * 0.95, 0.0, 1.0));
    float glint = smoothstep(1.5, 3.5, inside) * (1.0 - smoothstep(5.0, 8.0, inside)) * smoothstep(0.8, 0.99, -facing);
    col = mix(col, float3(1.0), glint * 0.45);
    // Hairline edge.
    col = mix(col, tint * 0.6 + 0.4, (1.0 - smoothstep(0.0, 1.2, inside)) * 0.8);

    float3 outCol = col * a + outside * (1.0 - a);
    float outA = a + min(outsideA, 1.0) * (1.0 - a);
    return half4(half3(outCol), half(outA));
}
