// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
// The shading of KORU, the same as the WebGL renderer and the previews: linear colours,
// light from the sky and the ground, a soft toon sun, a glossy highlight (_Gloss), a rim
// light, glowing colours (vertex alpha 0), the fog of the place, a filmic tone curve, and
// a dark outline (_Outline, in metres) drawn from the back of a slightly bigger hull, and
// grass swaying in the wind (_KoruWind).
Shader "Koru/Toon"
{
    Properties
    {
        _Gloss ("Gloss", Float) = 0
        _Outline ("Outline", Float) = 0
    }
    SubShader
    {
        Tags { "RenderType" = "Opaque" "Queue" = "Geometry" }

        CGINCLUDE
        #include "UnityCG.cginc"
        float4 _KoruSunDir;
        float4 _KoruSun;
        float4 _KoruSky;
        float4 _KoruGround;
        float4 _KoruFog;
        float4 _KoruFogRange;
        float _Gloss;
        float _Outline;
        float _KoruWind;

        struct appdata
        {
            float4 vertex : POSITION;
            float3 normal : NORMAL;
            float4 color : COLOR;
        };

        struct v2f
        {
            float4 pos : SV_POSITION;
            float3 normal : TEXCOORD0;
            float3 world : TEXCOORD1;
            float4 color : COLOR;
        };

        float3 Lin(float3 c)
        {
            #ifdef UNITY_COLORSPACE_GAMMA
            return GammaToLinearSpace(c);
            #else
            return c;
            #endif
        }

        float3 Finish(float3 rgb, float3 world)
        {
            float d = distance(_WorldSpaceCameraPos, world);
            float fog = saturate((d - _KoruFogRange.x) / max(_KoruFogRange.y - _KoruFogRange.x, 0.01));
            rgb = lerp(rgb, Lin(_KoruFog.rgb), fog);
            rgb = saturate((rgb * (2.51 * rgb + 0.03)) / (rgb * (2.43 * rgb + 0.59) + 0.14));
            float luma = dot(rgb, float3(0.299, 0.587, 0.114));
            rgb = saturate(lerp(luma.xxx, rgb, 1.2));
            #ifdef UNITY_COLORSPACE_GAMMA
            rgb = LinearToGammaSpace(rgb);
            #endif
            return rgb;
        }
        ENDCG

        // The outline: the back of a hull a little bigger than the shape.
        Pass
        {
            Cull Front
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag

            v2f vert(appdata v)
            {
                v2f o;
                float3 n = UnityObjectToWorldNormal(v.normal);
                float3 w = mul(unity_ObjectToWorld, v.vertex).xyz + n * _Outline;
                o.pos = UnityWorldToClipPos(w);
                o.normal = n;
                o.world = w;
                o.color = v.color;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                clip(_Outline - 0.0001);
                float3 base = GammaToLinearSpace(i.color.rgb);
                return fixed4(Finish(base * 0.12 + float3(0.008, 0.012, 0.02), i.world), 1);
            }
            ENDCG
        }

        Pass
        {
            Cull Off
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag

            v2f vert(appdata v)
            {
                v2f o;
                float3 w = mul(unity_ObjectToWorld, v.vertex).xyz;
                // Grass: the tips (alpha just under 1) sway in gusts of wind.
                float sway = saturate((1 - v.color.a) * 100) * step(0.98, v.color.a) * _KoruWind;
                float t = _Time.y;
                float gust = sin(t * 1.7 + w.x * 0.45 + w.z * 0.3) * 0.5 + 0.5;
                w.x += sway * (sin(t * 2.3 + w.x * 1.3 + w.z * 0.7) * 0.05 + gust * 0.08);
                w.z += sway * cos(t * 1.9 + w.z * 1.1) * 0.04;
                o.pos = UnityWorldToClipPos(w);
                o.normal = UnityObjectToWorldNormal(v.normal);
                o.world = w;
                o.color = v.color;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                float3 n = normalize(i.normal);
                float3 v = normalize(_WorldSpaceCameraPos - i.world);
                if (dot(n, v) < 0) n = -n;
                // Vertex colours are sRGB in every colour space.
                float3 base = GammaToLinearSpace(i.color.rgb);
                float3 l = -_KoruSunDir.xyz;
                float ndl = dot(n, l);
                float diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
                float3 hemi = lerp(Lin(_KoruGround.rgb), Lin(_KoruSky.rgb), n.y * 0.5 + 0.5);
                float3 h = normalize(l + v);
                float spec = smoothstep(0.55, 0.7, pow(max(dot(n, h), 0), 32)) * _Gloss;
                float rim = pow(1 - max(dot(n, v), 0), 3);
                float3 sun = Lin(_KoruSun.rgb);
                float3 lit = base * (hemi * 0.42 + sun * diff * 1.3) + sun * spec * 0.55 + (sun * diff + hemi) * rim * 0.22;
                float3 rgb = lerp(base * 1.15, lit, i.color.a > 0.98 ? 1 : i.color.a);
                return fixed4(Finish(rgb, i.world), 1);
            }
            ENDCG
        }
    }
}
