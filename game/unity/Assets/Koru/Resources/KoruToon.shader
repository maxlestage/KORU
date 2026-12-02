// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
// The toon shading of KORU: two soft light bands, a rim light, glowing colours (vertex
// alpha 0) and the fog of the place. The same formulas as koru-view's preview renderer.
Shader "Koru/Toon"
{
    SubShader
    {
        Tags { "RenderType" = "Opaque" "Queue" = "Geometry" }
        Cull Off
        Pass
        {
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            #pragma multi_compile_fog
            #include "UnityCG.cginc"

            float4 _KoruSunDir;
            float4 _KoruSun;
            float4 _KoruAmbient;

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
                UNITY_FOG_COORDS(2)
            };

            v2f vert(appdata v)
            {
                v2f o;
                o.pos = UnityObjectToClipPos(v.vertex);
                o.normal = UnityObjectToWorldNormal(v.normal);
                o.world = mul(unity_ObjectToWorld, v.vertex).xyz;
                o.color = v.color;
                UNITY_TRANSFER_FOG(o, o.pos);
                return o;
            }

            fixed4 frag(v2f i, fixed facing : VFACE) : SV_Target
            {
                float3 n = normalize(i.normal) * (facing > 0 ? 1 : -1);
                float3 c = i.color.rgb;
                #ifndef UNITY_COLORSPACE_GAMMA
                c = GammaToLinearSpace(c);
                #endif
                float ndl = dot(n, -_KoruSunDir.xyz);
                float band = smoothstep(-0.05, 0.05, ndl) * 0.55 + smoothstep(0.45, 0.55, ndl) * 0.3;
                float3 v = normalize(_WorldSpaceCameraPos - i.world);
                float rim = pow(1 - saturate(dot(n, v)), 3) * 0.35;
                float3 lit = c * (_KoruAmbient.rgb * 0.75 + _KoruSun.rgb * band) + _KoruSun.rgb * rim * 0.6;
                fixed4 col = fixed4(lerp(c, lit, i.color.a), 1);
                if (distance(_WorldSpaceCameraPos, i.world) < 60) { UNITY_APPLY_FOG(i.fogCoord, col); }
                return col;
            }
            ENDCG
        }
    }
}
