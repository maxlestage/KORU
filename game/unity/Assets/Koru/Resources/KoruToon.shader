// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
// The shading of KORU, the same as the WebGL renderer and the previews (the style of each
// part comes from Rust: koru_view_part_style): linear colours,
// light from the sky and the ground, a soft toon sun, a glossy highlight (_Gloss), a rim
// light, glowing colours (vertex alpha 0), the fog of the place, a filmic tone curve, and
// a dark outline (_Outline, in metres) drawn from the back of a slightly bigger hull, and
// grass swaying in the wind (_KoruWind).
Shader "Koru/Toon"
{
    Properties
    {
        _MainTex ("Texture (the characters)", 2D) = "white" {}
        _Gloss ("Gloss", Float) = 0
        _Outline ("Outline", Float) = 0
        _Fog ("Fog", Float) = 1
        _Near ("Near fade", Float) = 0
        _Detail ("Pattern", Float) = 0
        [Enum(Off, 0, On, 1)] _ZWrite ("Depth write", Float) = 1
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
        float _Fog;
        float _Near;
        float4 _KoruFocus;
        float _Detail;
        float _KoruWind;
        sampler2D _MainTex;

        // The texture's colour, linear (Unity decodes sRGB textures in a linear project).
        float3 Texel(float2 uv)
        {
            float3 t = tex2D(_MainTex, uv).rgb;
            #ifdef UNITY_COLORSPACE_GAMMA
            return GammaToLinearSpace(t);
            #else
            return t;
            #endif
        }

        struct appdata
        {
            float4 vertex : POSITION;
            float3 normal : NORMAL;
            float4 color : COLOR;
            float2 uv : TEXCOORD0;
        };

        struct v2f
        {
            float4 pos : SV_POSITION;
            float3 normal : TEXCOORD0;
            float3 world : TEXCOORD1;
            float4 color : COLOR;
            float2 uv : TEXCOORD2;
        };

        float3 Lin(float3 c)
        {
            #ifdef UNITY_COLORSPACE_GAMMA
            return GammaToLinearSpace(c);
            #else
            return c;
            #endif
        }

        float Hash(float2 p)
        {
            return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453);
        }

        float Noise(float2 p)
        {
            float2 i = floor(p);
            float2 f = frac(p);
            f = f * f * (3 - 2 * f);
            return lerp(lerp(Hash(i), Hash(i + float2(1, 0)), f.x),
                        lerp(Hash(i + float2(0, 1)), Hash(i + float2(1, 1)), f.x), f.y);
        }

        float3 Finish(float3 rgb, float3 world)
        {
            float d = distance(_WorldSpaceCameraPos, world);
            float fog = saturate((d - _KoruFogRange.x) / max(_KoruFogRange.y - _KoruFogRange.x, 0.01)) * _Fog;
            rgb = lerp(rgb, Lin(_KoruFog.rgb), fog);
            rgb = saturate((rgb * (2.51 * rgb + 0.03)) / (rgb * (2.43 * rgb + 0.59) + 0.14));
            float luma = dot(rgb, float3(0.299, 0.587, 0.114));
            rgb = saturate(lerp(luma.xxx, rgb, 1.2));
            #ifdef UNITY_COLORSPACE_GAMMA
            rgb = LinearToGammaSpace(rgb);
            #endif
            return rgb;
        }

        // Props right in front of the camera fade away, and those between the camera and
        // the character open around the line of sight: a tree never hides it.
        void SeeThrough(float3 world, float4 pos)
        {
            float2 pixel = floor(pos.xy);
            float pattern = frac(sin(dot(pixel, float2(12.9898, 78.233))) * 43758.5453);
            float dist = distance(_WorldSpaceCameraPos, world);
            if (dist < _Near) clip((dist - _Near * 0.4) / (_Near * 0.6) - pattern);
            if (_Near > 0 && _KoruFocus.w > 0)
            {
                float3 seg = _KoruFocus.xyz - _WorldSpaceCameraPos;
                float len = max(length(seg), 1e-3);
                float along = dot(world - _WorldSpaceCameraPos, seg) / len;
                float off = distance(world, _WorldSpaceCameraPos + seg * saturate(along / len));
                // Open in front of the character, never at it or behind it.
                clip(max(smoothstep(0.45, 1.0, off / 1.7), 1 - smoothstep(0.25, 0.6, len - along)) - pattern);
            }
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
                o.uv = v.uv;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                clip(_Outline - 0.0001);
                SeeThrough(i.world, i.pos);
                float3 base = GammaToLinearSpace(i.color.rgb);
                return fixed4(Finish(base * 0.12 + float3(0.008, 0.012, 0.02), i.world), 1);
            }
            ENDCG
        }

        Pass
        {
            Cull Off
            ZWrite [_ZWrite]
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
                o.uv = v.uv;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                SeeThrough(i.world, i.pos);
                float dist = distance(_WorldSpaceCameraPos, i.world);
                float3 n = normalize(i.normal);
                float3 v = normalize(_WorldSpaceCameraPos - i.world);
                if (dot(n, v) < 0) n = -n;
                // Vertex colours are sRGB in every colour space; the texture is white for
                // everything but the characters.
                float3 base = GammaToLinearSpace(i.color.rgb) * Texel(i.uv);
                float2 q = i.world.xz;
                if (_Detail > 1.5)
                {
                    // Water: ripples drifting with the current, and glints of light.
                    float t = _Time.y;
                    float r1 = Noise(q * 0.9 + float2(t * 0.35, t * 0.6));
                    float r2 = Noise(q * 2.7 - float2(t * 0.5, t * 0.2));
                    base *= 0.85 + r1 * 0.2 + r2 * 0.12;
                    base += float3(0.5, 0.6, 0.65) * smoothstep(0.82, 0.95, r1 * 0.6 + r2 * 0.4);
                }
                else if (_Detail > 0.5)
                {
                    // The land up close: patches, sun-dried spots and fine grain.
                    float n1 = Noise(q * 0.31);
                    float n2 = Noise(q * 1.3 + 17);
                    float n3 = Noise(q * 5.1 + 41);
                    float close = 1 - smoothstep(14, 40, dist);
                    base *= 1 + (n1 - 0.5) * 0.3 + ((n2 - 0.5) * 0.22 + (n3 - 0.5) * 0.18) * close;
                    base = lerp(base, base * float3(1.18, 1.08, 0.7), smoothstep(0.6, 0.85, n1) * 0.55);
                }
                float3 l = -_KoruSunDir.xyz;
                float ndl = dot(n, l);
                float diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
                float3 hemi = lerp(Lin(_KoruGround.rgb), Lin(_KoruSky.rgb), n.y * 0.5 + 0.5);
                float3 h = normalize(l + v);
                // A crisp highlight and a soft sheen, like a glazed figurine.
                float ndh = max(dot(n, h), 0);
                float spec = (smoothstep(0.6, 0.78, pow(ndh, 40)) * 0.8 + pow(ndh, 8) * 0.25) * _Gloss;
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
