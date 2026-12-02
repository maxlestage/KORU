// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
using System.Linq;
using UnityEditor;
using UnityEditor.Build;

namespace Koru.Editor
{
    /// The builds, from the command line (CI): Android (IL2CPP, ARM64 + ARMv7, APK) and
    /// iOS (an Xcode project, signed afterwards). The native library comes from Rust:
    /// Assets/Plugins/Android/libs/<abi>/libkoru.so and Assets/Plugins/iOS/libkoru.a.
    public static class KoruBuild
    {
        static string Arg(string name, string fallback)
        {
            var args = Environment.GetCommandLineArgs();
            int i = Array.IndexOf(args, name);
            return i >= 0 && i + 1 < args.Length ? args[i + 1] : fallback;
        }

        static string[] Scenes()
        {
            return EditorBuildSettings.scenes.Where(s => s.enabled).Select(s => s.path).ToArray();
        }

        static void Common()
        {
            PlayerSettings.companyName = "KORU";
            PlayerSettings.productName = "KORU";
            PlayerSettings.bundleVersion = Arg("-buildVersion", "0.1.0");
        }

        public static void BuildAndroid()
        {
            Common();
            PlayerSettings.SetApplicationIdentifier(NamedBuildTarget.Android, "com.koru.game");
            PlayerSettings.SetScriptingBackend(NamedBuildTarget.Android, ScriptingImplementation.IL2CPP);
            PlayerSettings.Android.targetArchitectures = AndroidArchitecture.ARM64 | AndroidArchitecture.ARMv7;
            EditorUserBuildSettings.buildAppBundle = false;
            Build(BuildTarget.Android, Arg("-customBuildPath", "Builds/Android/KORU.apk"));
        }

        public static void BuildiOS()
        {
            Common();
            PlayerSettings.SetApplicationIdentifier(NamedBuildTarget.iOS, "com.koru.game");
            Build(BuildTarget.iOS, Arg("-customBuildPath", "Builds/iOS"));
        }

        static void Build(BuildTarget target, string path)
        {
            var report = BuildPipeline.BuildPlayer(new BuildPlayerOptions
            {
                scenes = Scenes(),
                locationPathName = path,
                target = target,
                options = BuildOptions.None,
            });
            if (report.summary.result != UnityEditor.Build.Reporting.BuildResult.Succeeded)
                EditorApplication.Exit(1);
        }
    }
}
