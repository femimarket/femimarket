import org.jetbrains.kotlin.gradle.ExperimentalWasmDsl

buildscript {
    repositories { mavenCentral() }
    dependencies { classpath("dev.dirs:directories:26") }
}

plugins {
    alias(libs.plugins.kotlinMultiplatform)
    alias(libs.plugins.composeMultiplatform)
    alias(libs.plugins.composeCompiler)
    alias(libs.plugins.kotlinSerialization)
    alias(libs.plugins.openapiGenerator)
}

val web = file(dev.dirs.ProjectDirectories.from("market", "femi", "thebestapps").cacheDir)

kotlin {
    js {
        browser()
        binaries.executable()
        useEsModules()
    }

    @OptIn(ExperimentalWasmDsl::class)
    wasmJs {
        browser {
            // The Rust server serves the web app from its cache folder, named as its directories crate names it.
            distribution {
                outputDirectory = web
            }
        }
        binaries.executable()
    }

    val commonDeps = listOf(
//        compose.runtime,
//        compose.foundation,
//        compose.material3,
//        compose.ui,
//        compose.components.resources,
//        compose.components.uiToolingPreview,
//        libs.androidx.lifecycle.viewmodel,
//        libs.androidx.lifecycle.runtimeCompose,

        libs.ktor.client.core,
        libs.ktor.client.content.negotiation,
        libs.ktor.serialization.kotlinx.json,
        libs.ktor.client.websockets,
        libs.kotlinx.serialization.json,
        libs.ktor.client.logging,
        libs.ktor.client.auth,
//        libs.navigation.compose,
        libs.kotlinx.io.core,
        compose.materialIconsExtended,
        libs.kotlinx.coroutinesCore,
        libs.multiplatform.settings.no.arg,
//        libs.supabase.bom,
//        libs.supabase.auth,
//        libs.supabase.postgrest,
    )
    sourceSets {
        commonMain {
            kotlin.srcDirs(
                layout.buildDirectory.dir("generated/source/elevenlabs/src/main/kotlin"),
            )
        }
        commonMain.dependencies {
            implementation(projects.app.shared)

            implementation(libs.compose.ui)



            //!
            implementation(libs.compose.runtime)
            implementation(libs.compose.foundation)
            implementation(libs.compose.material3)


            commonDeps.forEach { implementation(it) }


            implementation(libs.openai.client)
            implementation(libs.kotlinx.datetime)

            implementation(libs.compose.components.resources)
            implementation(libs.compose.uiToolingPreview)
            implementation(libs.androidx.lifecycle.viewmodelCompose)
            implementation(libs.androidx.lifecycle.runtimeCompose)

        }
    }
}

// The service worker's SHELL line becomes this build's app files, so the worker keeps them all and drops an older
// build's. A changed list is a changed worker, so the browser installs it on the next load. The images under
// composeResources are not listed: each is kept when a page first uses it.
tasks.named("wasmJsBrowserDistribution") {
    val out: File = web
    doLast {
        val files = out.listFiles()!!
            .filter { it.isFile && !it.name.endsWith(".map") && it.name != "sw.js" && !it.name.endsWith(".LICENSE.txt") }
            .map { "/" + it.name }.sorted()
        val sw = out.resolve("sw.js")
        sw.writeText(sw.readText().replace(Regex("const SHELL = \\[[^\\]]*\\];"), "const SHELL = [${files.joinToString(", ") { "'$it'" }}];"))
    }
}

// media.video.worker.js is a file of its own, outside the app's bundle, so it imports mediabunny as mediabunny's own
// module file. That file is copied from the npm package this build installs, so the worker and the app's bundle
// are always the one version named in app/shared/build.gradle.kts.
tasks.named<Copy>("wasmJsProcessResources") {
    dependsOn(":kotlinWasmNpmInstall")
    from(rootProject.layout.buildDirectory.file("wasm/node_modules/mediabunny/dist/bundles/mediabunny.min.mjs"))
}
tasks.named<Copy>("jsProcessResources") {
    dependsOn(":kotlinNpmInstall")
    from(rootProject.layout.buildDirectory.file("js/node_modules/mediabunny/dist/bundles/mediabunny.min.mjs"))
}
