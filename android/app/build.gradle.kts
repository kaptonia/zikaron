import org.jetbrains.kotlin.gradle.dsl.JvmTarget
import java.nio.file.Files

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

layout.buildDirectory.set(rootProject.layout.projectDirectory.dir("target/gradle/app"))

val product: File = rootDir.parentFile
val rustDir: File = File(rootDir, "rust")
val cargoToml: String = File(product, "crates/app/Cargo.toml").readText()
val productVersion: String = Regex("""(?m)^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"""").find(cargoToml)!!.groupValues[1]
val smallVersion: Int = File(product, "crates/zikaron-os/small-version").readText().trim().toInt()

fun androidVersion(product: String, small: Int): Pair<Int, String> {
    val parts = product.split('.').map(String::toInt)
    if (parts.size != 3 || parts[1] !in 0..99 || parts[2] !in 0..99) throw GradleException("minor and patch must each stay under 100: $product")
    if (small !in 0..98) throw GradleException("the small version must be 0 to 98, not $small")
    val code = (parts[0] * 10000 + parts[1] * 100 + parts[2]) * 100 + small + 1
    return code to if (small == 0) product else "$product.$small"
}

val appVersion: Pair<Int, String> = androidVersion(productVersion, smallVersion)
val bundleId: String = Regex("""<key>CFBundleIdentifier</key>\s*<string>([^<]+)</string>""").find(File(product, "packaging/macos/Info.plist").readText())!!.groupValues[1]

val androidTarget = "aarch64-linux-android"
val androidApi = 30
val rustLibs = layout.buildDirectory.dir("rust/jniLibs")
val bindingsFile = "uniffi/zikaron_mobile/zikaron_mobile.kt"
val bindingsHome: File = file("src/main/kotlin")

fun env(name: String): String? = System.getenv(name)?.takeIf { it.isNotEmpty() }

fun cargoTargetDir(): File = env("CARGO_TARGET_DIR")?.let { if (File(it).isAbsolute) File(it) else File(rustDir, it) } ?: File(rustDir, "target")

val stableRoot = File("/tmp/zikaron-android")

fun hostTag(): String {
    val os = System.getProperty("os.name").lowercase()
    return when {
        os.contains("mac") -> "darwin-x86_64"
        os.contains("linux") -> "linux-x86_64"
        else -> throw GradleException("the Android library builds on macOS or Linux, not $os")
    }
}

fun ndkBin(): File {
    val ndk = env("ANDROID_NDK_HOME") ?: env("ANDROID_NDK_ROOT") ?: throw GradleException("set ANDROID_NDK_HOME to the NDK (r27c)")
    return File(ndk, "toolchains/llvm/prebuilt/${hostTag()}/bin")
}

fun remaps(): List<String> {
    val home = env("HOME")
    val pairs = mutableListOf<Pair<String, String>>()
    if (home != null) pairs += home to "/home"
    (env("CARGO_HOME") ?: home?.let { "$it/.cargo" })?.let { pairs += it to "/cargo" }
    (env("RUSTUP_HOME") ?: home?.let { "$it/.rustup" })?.let { pairs += it to "/rustup" }
    pairs += product.canonicalPath to "/zikaron"
    pairs += stableRoot.path to "/zikaron"
    pairs += cargoTargetDir().canonicalPath to "/target"
    if (env("CARGO_TARGET_DIR") == null) pairs += File(stableRoot, "android/rust/target").path to "/target"
    return pairs.map { (from, to) -> "--remap-path-prefix=$from=$to" }
}

fun tomlList(items: List<String>): String = items.joinToString(", ", "[", "]") { "\"" + it.replace("\\", "\\\\").replace("\"", "\\\"") + "\"" }

fun hostLibrary(): File {
    val os = System.getProperty("os.name").lowercase()
    val name = if (os.contains("mac")) "libzikaron_mobile.dylib" else "libzikaron_mobile.so"
    return File(cargoTargetDir(), "release/$name")
}

val androidNotices = layout.buildDirectory.file("rust/android-libraries.txt")

fun licencesOf(pom: File): List<String> {
    val doc = javax.xml.parsers.DocumentBuilderFactory.newInstance().apply { isNamespaceAware = false }.newDocumentBuilder().parse(pom)
    val nodes = doc.getElementsByTagName("license")
    return (0 until nodes.length).mapNotNull { i ->
        val e = nodes.item(i) as org.w3c.dom.Element
        e.getElementsByTagName("name").item(0)?.textContent?.trim()?.takeIf { it.isNotEmpty() }
    }
}

val gradleNotices = tasks.register("gradleNotices") {
    outputs.file(androidNotices)
    outputs.upToDateWhen { false }
    doLast {
        val ids = configurations.getByName("releaseRuntimeClasspath").incoming.resolutionResult.allComponents
            .mapNotNull { it.id as? org.gradle.api.artifacts.component.ModuleComponentIdentifier }
            .sortedBy { "${it.group}:${it.module}:${it.version}" }
        val poms = dependencies.createArtifactResolutionQuery().forComponents(ids)
            .withArtifacts(org.gradle.maven.MavenModule::class.java, org.gradle.maven.MavenPomArtifact::class.java).execute()
            .resolvedComponents.associate { c -> c.id to c.getArtifacts(org.gradle.maven.MavenPomArtifact::class.java).filterIsInstance<org.gradle.api.artifacts.result.ResolvedArtifactResult>().firstOrNull()?.file }
        fun pomOf(g: String, a: String, v: String): File? = dependencies.createArtifactResolutionQuery().forModule(g, a, v)
            .withArtifacts(org.gradle.maven.MavenModule::class.java, org.gradle.maven.MavenPomArtifact::class.java).execute()
            .resolvedComponents.firstOrNull()?.getArtifacts(org.gradle.maven.MavenPomArtifact::class.java)?.filterIsInstance<org.gradle.api.artifacts.result.ResolvedArtifactResult>()?.firstOrNull()?.file
        fun named(pom: File?, depth: Int): List<String> {
            if (pom == null || depth > 4) return emptyList()
            val own = licencesOf(pom)
            if (own.isNotEmpty()) return own
            val doc = javax.xml.parsers.DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(pom)
            val parent = doc.getElementsByTagName("parent").item(0) as? org.w3c.dom.Element ?: return emptyList()
            val at = { tag: String -> parent.getElementsByTagName(tag).item(0)?.textContent?.trim().orEmpty() }
            return named(pomOf(at("groupId"), at("artifactId"), at("version")), depth + 1)
        }
        val text = StringBuilder("Android libraries\n\n")
        for (id in ids) {
            val named = named(poms[id], 0)
            text.append("${id.group}:${id.module} ${id.version} \u00b7 ${if (named.isEmpty()) "(no licence named in its POM)" else named.joinToString(" OR ")}\n")
        }
        val out = androidNotices.get().asFile
        out.parentFile.mkdirs()
        out.writeText(text.toString())
    }
}

val cargoAndroid = tasks.register<Exec>("cargoAndroid") {
    dependsOn(gradleNotices)
    workingDir = rustDir
    executable = env("CARGO") ?: "cargo"
    args("build", "--release", "--locked", "--manifest-path", File(stableRoot, "android/rust/Cargo.toml").path, "--target", androidTarget, "-p", "zikaron-mobile", "--lib", "--config", "target.$androidTarget.rustflags=${tomlList(remaps())}")
    doFirst {
        val link = stableRoot.toPath()
        Files.deleteIfExists(link)
        Files.createSymbolicLink(link, product.canonicalFile.toPath())
    }
    val bin = ndkBin()
    val clang = File(bin, "$androidTarget$androidApi-clang").path
    environment("CC_aarch64_linux_android", clang)
    environment("CXX_aarch64_linux_android", File(bin, "$androidTarget$androidApi-clang++").path)
    environment("AR_aarch64_linux_android", File(bin, "llvm-ar").path)
    environment("CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER", clang)
    environment.remove("RUSTFLAGS")
    environment.remove("CARGO_ENCODED_RUSTFLAGS")
    environment.remove("CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS")
    environment("ZIKARON_GRADLE_NOTICES", androidNotices.get().asFile.path)
    outputs.upToDateWhen { false }
    doLast {
        val so = File(cargoTargetDir(), "$androidTarget/release/libzikaron_mobile.so")
        project.exec {
            workingDir = product
            executable = env("CARGO") ?: "cargo"
            args("run", "--release", "--locked", "--quiet", "-p", "zikaron-pack", "--", "elf-needed", so.path)
        }
        val into = rustLibs.get().dir("arm64-v8a").asFile
        into.mkdirs()
        so.copyTo(File(into, so.name), overwrite = true)
    }
}

val bindingsOut = layout.buildDirectory.dir("rust/bindings")

val bindingsGenerate = tasks.register<Exec>("bindingsGenerate") {
    workingDir = rustDir
    executable = env("CARGO") ?: "cargo"
    args("build", "--release", "--locked", "--manifest-path", "uniffi-bindgen/Cargo.toml")
    environment("CARGO_TARGET_DIR", cargoTargetDir().path)
    outputs.upToDateWhen { false }
    doLast {
        project.exec {
            workingDir = rustDir
            executable = env("CARGO") ?: "cargo"
            args("build", "--release", "--locked", "-p", "zikaron-mobile", "--lib")
        }
        val out = bindingsOut.get().asFile
        out.deleteRecursively()
        project.exec {
            workingDir = rustDir
            executable = File(cargoTargetDir(), "release/uniffi-bindgen").path
            args("generate", "--library", hostLibrary().path, "--language", "kotlin", "--out-dir", out.path, "--no-format")
        }
    }
}

tasks.register("bindingsCheck") {
    dependsOn(bindingsGenerate)
    doLast {
        val made = bindingsOut.get().file(bindingsFile).asFile
        val kept = File(bindingsHome, bindingsFile)
        if (!kept.exists() || made.readBytes().contentEquals(kept.readBytes()).not()) {
            throw GradleException("the Kotlin bindings in the tree are not what the library writes: run bindingsWrite")
        }
        logger.lifecycle("bindings: the tree's ${kept.name} is what the library writes (${made.length()} bytes)")
    }
}

tasks.register("bindingsWrite") {
    dependsOn(bindingsGenerate)
    doLast {
        val made = bindingsOut.get().file(bindingsFile).asFile
        val kept = File(bindingsHome, bindingsFile)
        kept.parentFile.mkdirs()
        made.copyTo(kept, overwrite = true)
    }
}

android {
    namespace = bundleId
    compileSdk = 35
    buildToolsVersion = "35.0.1"

    defaultConfig {
        applicationId = bundleId
        minSdk = 30
        targetSdk = 35
        versionCode = appVersion.first
        versionName = appVersion.second
        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            isShrinkResources = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = false
    }

    packaging {
        jniLibs {
            keepDebugSymbols += "**/*.so"
        }
    }

    lint {
        checkReleaseBuilds = false
    }

    testOptions {
        unitTests.all { test ->
            for (product in listOf("0.2.5", "0.2.6")) for (small in listOf(-1, 0, 1, 98, 99)) {
                test.systemProperty("zikaron.androidVersion.$product.$small", runCatching { androidVersion(product, small) }.fold({ (c, n) -> "$c $n" }, { "refused: ${it.message}" }))
            }
        }
    }

    dependenciesInfo {
        includeInApk = false
        includeInBundle = false
    }

    sourceSets["main"].jniLibs.srcDir(rustLibs)
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

tasks.named("preBuild") {
    dependsOn(cargoAndroid)
}

dependencies {
    implementation(platform("androidx.compose:compose-bom:2025.10.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.activity:activity-compose:1.10.1")
    implementation("net.java.dev.jna:jna:5.18.1@aar")
    implementation("androidx.camera:camera-camera2:1.4.2")
    implementation("androidx.camera:camera-lifecycle:1.4.2")
    implementation("androidx.camera:camera-view:1.4.2")
    implementation("com.google.zxing:core:3.5.3")
    testImplementation("junit:junit:4.13.2")
}
