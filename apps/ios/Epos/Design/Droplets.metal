#include <metal_stdlib>
#include <SwiftUI/SwiftUI_Metal.h>
using namespace metal;

// Liquid glass for Epos (PLAN §4.2, §4.5).
//
// Shapes are rounded rectangles and circles whose outlines are warped by a
// slowly moving field, so they never sit still as geometry: they breathe.
// Shapes merge through a smooth minimum, so two that come close grow a
// liquid neck and pull apart like droplets. The surface is lit as glass: a
// bright fresnel rim tinted with the aether accent, a specular band where
// the light catches the upper-left edge, a soft caustic opposite it, and an
// outer glow when a shape is "excited" (while the learner types).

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
        float r = min(b[4], min(h.x, h.y));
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

    // Outside: soft shadow below, aether halo around excited shapes.
    // (Far from every shape there is no shadow or halo to draw.)
    float sd = d < 44.0 ? scene(p - float2(0.0, 8.0), shapes, n, k, t).d : 1e5;
    float shadowA = float(shadow.a) * (1.0 - smoothstep(-8.0, 26.0, sd));
    float haloA = glow * 0.42 * exp(-max(d, 0.0) / 16.0);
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
    float rim = 1.0 - smoothstep(0.0, 20.0, inside);      // 1 at the edge
    float dome = smoothstep(0.0, 64.0, inside);           // 1 deep inside
    float facing = dot(g, normalize(float2(-0.55, -0.83))); // edge facing the light

    float3 col = mix(float3(shade.rgb), float3(fill.rgb), dome);
    // Refraction tints the band inside the edge; excitement deepens it.
    col = mix(col, tint, pow(rim, 1.4) * (0.28 + 0.5 * glow));
    // Caustic: light focused through the drop onto its far edge.
    col = mix(col, tint * 0.85, pow(rim, 1.2) * smoothstep(0.0, 1.0, -facing) * (0.22 + 0.25 * glow));
    // Specular highlight where the light catches the edge.
    float spec = pow(rim, 2.5) * smoothstep(0.5, 1.0, facing);
    col = mix(col, float3(1.0), clamp(spec * 0.95, 0.0, 1.0));
    // A thin bright line right at the edge reads as glass.
    col = mix(col, float3(1.0), (1.0 - smoothstep(0.0, 1.6, inside)) * 0.7);

    float3 outCol = col * a + outside * (1.0 - a);
    float outA = a + min(outsideA, 1.0) * (1.0 - a);
    return half4(half3(outCol), half(outA));
}
