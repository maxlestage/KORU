// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System.Collections.Generic;
using UnityEngine;

namespace Koru
{
    /// The 3D scene: the place, the creatures where the staging puts them, the camera,
    /// the light and the effects of each tap. Everything comes from Rust (koru-view).
    public sealed class KoruScene : MonoBehaviour
    {
        sealed class Actor
        {
            public KoruActorDto Dto;
            public KoruModelView View;
            public float EffectStart = -100f;
            public uint EffectAnim;
        }

        sealed class Particle
        {
            public KoruModelView View;
            public float Start;
        }

        sealed class Pending
        {
            public float At;
            public KoruEffectDto Effect;
        }

        Material material;
        Material creatureMaterial;
        Camera view;
        Light sun;
        KoruModelView place;
        string placeName;
        readonly Dictionary<string, Actor> actors = new Dictionary<string, Actor>();
        readonly List<Particle> particles = new List<Particle>();
        readonly List<Pending> pending = new List<Pending>();
        Vector3 cameraPosition = new Vector3(0f, 1.6f, -3.9f);
        Vector3 cameraTarget = new Vector3(0f, 0.55f, 1.4f);
        float cameraFov = 50f;

        /// Decorative motions stay still (the player's "reduce motion" setting).
        public bool Calm;
        /// Vibrations (the player's "haptics" setting).
        public bool Haptics = true;

        public void Init(Camera camera)
        {
            view = camera;
            var shader = Shader.Find("Koru/Toon");
            material = new Material(shader != null ? shader : Shader.Find("Unlit/Color"));
            // Creatures shine a little and get an outline (a place shares one material with
            // its sky, so it keeps none).
            creatureMaterial = new Material(material);
            creatureMaterial.SetFloat("_Gloss", 1f);
            creatureMaterial.SetFloat("_Outline", 0.022f);
            var light = new GameObject("Sun");
            light.transform.SetParent(transform, false);
            sun = light.AddComponent<Light>();
            sun.type = LightType.Directional;
            sun.shadows = LightShadows.None;
            view.transform.position = cameraPosition;
            view.transform.LookAt(cameraTarget);
        }

        static Vector3 V(float[] a)
        {
            return a != null && a.Length >= 3 ? new Vector3(a[0], a[1], a[2]) : Vector3.zero;
        }

        static Color C(float[] e, int i)
        {
            return new Color(e[i], e[i + 1], e[i + 2], 1f);
        }

        void Environment(float[] e)
        {
            if (e == null) return;
            view.clearFlags = CameraClearFlags.SolidColor;
            view.backgroundColor = C(e, 3);
            // The fog is the shader's own, as in WebGL and the previews.
            RenderSettings.fog = false;
            Shader.SetGlobalColor("_KoruFog", C(e, 6));
            Shader.SetGlobalVector("_KoruFogRange", new Vector4(e[9], e[10], 0f, 0f));
            var direction = new Vector3(e[11], e[12], e[13]);
            sun.transform.rotation = Quaternion.LookRotation(direction);
            sun.color = C(e, 14);
            RenderSettings.ambientMode = UnityEngine.Rendering.AmbientMode.Flat;
            RenderSettings.ambientLight = C(e, 17);
            Shader.SetGlobalVector("_KoruSunDir", direction.normalized);
            Shader.SetGlobalColor("_KoruSun", C(e, 14));
            // Light from the sky above and from the ground below.
            var ambient = C(e, 17);
            var top = C(e, 0);
            Shader.SetGlobalColor("_KoruSky", new Color((ambient.r + top.r) * 0.55f, (ambient.g + top.g) * 0.55f, (ambient.b + top.b) * 0.55f));
            Shader.SetGlobalColor("_KoruGround", new Color(ambient.r * 0.5f + 0.06f, ambient.g * 0.55f + 0.08f, ambient.b * 0.4f + 0.03f));
        }

        /// Shows the staging of the game (koru_game_stage).
        public void Show(KoruStageDto stage)
        {
            if (stage == null) return;
            if (stage.place != placeName)
            {
                if (place != null) place.Destroy();
                place = KoruModelView.Place(stage.place, transform, material);
                placeName = stage.place;
                if (place != null) Environment(place.Environment);
            }
            var seen = new HashSet<string>();
            var actorsNow = stage.actors ?? new KoruActorDto[0];
            for (int i = 0; i < actorsNow.Length; i++)
            {
                var a = actorsNow[i];
                string key = a.role == "wild" ? "wild" : "team" + i;
                seen.Add(key);
                Actor actor;
                if (!actors.TryGetValue(key, out actor) || actor.Dto.species != a.species || actor.Dto.stage != a.stage)
                {
                    if (actor != null) actor.View.Destroy();
                    actor = new Actor { View = KoruModelView.Creature(a.species, a.stage, transform, creatureMaterial) };
                    if (actor.View == null) continue;
                    actor.View.Root.transform.localPosition = V(a.position);
                    actors[key] = actor;
                }
                actor.Dto = a;
            }
            var gone = new List<string>();
            foreach (var pair in actors) if (!seen.Contains(pair.Key)) gone.Add(pair.Key);
            foreach (var key in gone)
            {
                actors[key].View.Destroy();
                actors.Remove(key);
            }
            if (stage.camera != null)
            {
                cameraPosition = V(stage.camera.position);
                cameraTarget = V(stage.camera.target);
                cameraFov = stage.camera.fov;
            }
        }

        /// Plays the effects of a tap, each at its time.
        public void Play(KoruEffectDto[] effects)
        {
            if (effects == null) return;
            foreach (var e in effects) pending.Add(new Pending { At = Time.time + e.delay, Effect = e });
        }

        IEnumerable<Actor> Targets(string target)
        {
            foreach (var pair in actors)
            {
                var role = pair.Value.Dto.role;
                if (target == "team" ? role != "wild" : role == target) yield return pair.Value;
            }
        }

        void Fire(KoruEffectDto e)
        {
            foreach (var actor in Targets(e.target))
            {
                if (e.anim > 0)
                {
                    actor.EffectAnim = (uint)e.anim;
                    actor.EffectStart = Time.time;
                }
                if (!string.IsNullOrEmpty(e.particles))
                {
                    for (int i = 0; i < e.count; i++)
                    {
                        var p = KoruModelView.Particle(e.particles, transform, material);
                        if (p == null) break;
                        var spread = Random.insideUnitCircle * 0.35f;
                        p.Root.transform.localPosition = actor.View.Root.transform.localPosition + new Vector3(spread.x, 0.7f + Random.value * 0.3f, spread.y - 0.2f);
                        particles.Add(new Particle { View = p, Start = Time.time + i * 0.08f });
                    }
                }
            }
#if UNITY_ANDROID || UNITY_IOS
            if (e.haptic && Haptics) Handheld.Vibrate();
#endif
        }

        void Update()
        {
            float t = Time.time;
            float k = 1f - Mathf.Exp(-4f * Time.deltaTime);
            for (int i = pending.Count - 1; i >= 0; i--)
            {
                if (pending[i].At <= t)
                {
                    Fire(pending[i].Effect);
                    pending.RemoveAt(i);
                }
            }
            // The grass sways in the wind, unless motions are reduced.
            Shader.SetGlobalFloat("_KoruWind", Calm ? 0f : 1f);
            if (place != null) place.Animate(t, Calm);
            foreach (var actor in actors.Values)
            {
                var root = actor.View.Root.transform;
                root.localPosition = Vector3.Lerp(root.localPosition, V(actor.Dto.position), k);
                var roll = actor.Dto.resting ? 12f : 0f;
                root.localRotation = Quaternion.Slerp(root.localRotation, Quaternion.Euler(0f, actor.Dto.yaw, roll), k);
                root.localScale = Vector3.one * (actor.Dto.scale > 0 ? actor.Dto.scale : 1f);
                actor.View.Animate(t, Calm || actor.Dto.resting);
                float age = t - actor.EffectStart;
                if (age >= 0f && age < 1.2f) KoruModelView.Pose(actor.View.Body, Vector3.zero, actor.EffectAnim, 0f, 1f, age, false);
                else KoruModelView.Pose(actor.View.Body, Vector3.zero, 0, 0f, 1f, 0f, false);
            }
            for (int i = particles.Count - 1; i >= 0; i--)
            {
                float age = t - particles[i].Start;
                particles[i].View.Root.SetActive(age >= 0f);
                particles[i].View.Animate(Mathf.Max(age, 0f), false);
                if (age > 1.3f)
                {
                    particles[i].View.Destroy();
                    particles.RemoveAt(i);
                }
            }
            view.transform.position = Vector3.Lerp(view.transform.position, cameraPosition, k);
            var look = Quaternion.LookRotation(cameraTarget - view.transform.position);
            view.transform.rotation = Quaternion.Slerp(view.transform.rotation, look, k * 1.5f);
            view.fieldOfView = Mathf.Lerp(view.fieldOfView, cameraFov, k);
        }
    }
}
