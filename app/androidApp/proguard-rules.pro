# Ktor's debugger check names two desktop Java classes Android does not have. These two lines are the ones R8
# wrote itself, in build/outputs/mapping/release/missing_rules.txt.
-dontwarn java.lang.management.ManagementFactory
-dontwarn java.lang.management.RuntimeMXBean

# Koog's nodeLLMRequestStreaming passes its own type parameter to typeOf, so kotlin-reflect looks the function up by
# its Kotlin metadata and its JVM signature (as written at compile time) in AIAgentNodesKt: the function, its class's
# metadata and the names of the types in that signature must stay as they are.
-keep class ai.koog.agents.core.dsl.extension.AIAgentNodesKt { *** nodeLLMRequestStreaming(...); }
-keepnames class ai.koog.prompt.structure.StructureDefinition
-keepnames class ai.koog.agents.core.dsl.builder.AIAgentNodeDelegate
# Its last parameter is a suspend function, kept in the metadata as kotlin.jvm.functions.Function2.
-keepnames class kotlin.jvm.functions.Function2
# Koog's node() takes typeOf of each node's input and output: kotlin-reflect then reads the type parameters of the
# generic classes in them (Flow<StreamFrame> here) from the class itself, which may be renamed.
-keep,allowobfuscation interface kotlinx.coroutines.flow.Flow
