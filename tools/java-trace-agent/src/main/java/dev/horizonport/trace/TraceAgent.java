package dev.horizonport.trace;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import java.util.HashSet;
import java.util.Set;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.commons.AdviceAdapter;

public final class TraceAgent {
    private TraceAgent() {}

    public static void premain(String arguments, Instrumentation instrumentation) {
        String agentArgs = arguments == null ? "" : arguments;
        TraceRecorder.configure(agentArgs);
        instrumentation.addTransformer(new ModTransformer(parseIncludes(agentArgs)), false);
        TraceRecorder.event("agent-start", "java-trace-agent", "premain", "");
    }

    private static Set<String> parseIncludes(String arguments) {
        Set<String> prefixes = new HashSet<>();
        for (String part : arguments.split(";")) {
            if (part.startsWith("include=")) {
                for (String prefix : part.substring(8).split(",")) {
                    String normalized = prefix.trim().replace('.', '/');
                    if (!normalized.isEmpty()) prefixes.add(normalized.endsWith("/") ? normalized : normalized + "/");
                }
            }
        }
        return prefixes;
    }

    private static final class ModTransformer implements ClassFileTransformer {
        private final Set<String> includes;

        private ModTransformer(Set<String> includes) { this.includes = includes; }

        private final Set<String> ignored = Set.of(
            "java/", "javax/", "jdk/", "sun/", "com/sun/",
            "org/objectweb/asm/", "dev/horizonport/trace/",
            "net/minecraft/", "net/fabricmc/", "net/neoforged/",
            "org/jetbrains/", "org/slf4j/", "com/google/"
        );

        @Override
        public byte[] transform(
            ClassLoader loader,
            String className,
            Class<?> classBeingRedefined,
            ProtectionDomain protectionDomain,
            byte[] classfileBuffer
        ) {
            if (className == null || ignored.stream().anyMatch(className::startsWith)) return null;
            if (!includes.isEmpty() && includes.stream().noneMatch(className::startsWith)) return null;
            TraceRecorder.event("class-transform", className, "<transform>", "");
            try {
                ClassReader reader = new ClassReader(classfileBuffer);
                ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_FRAMES | ClassWriter.COMPUTE_MAXS) {
                    @Override
                    protected String getCommonSuperClass(String left, String right) {
                        try { return super.getCommonSuperClass(left, right); }
                        catch (Throwable ignored) { return "java/lang/Object"; }
                    }
                };
                ClassVisitor visitor = new ClassVisitor(Opcodes.ASM9, writer) {
                    @Override
                    public MethodVisitor visitMethod(int access, String name, String descriptor, String signature, String[] exceptions) {
                        MethodVisitor delegate = super.visitMethod(access, name, descriptor, signature, exceptions);
                        if (delegate == null || name.startsWith("<") || (access & (Opcodes.ACC_ABSTRACT | Opcodes.ACC_NATIVE)) != 0) return delegate;
                        return new AdviceAdapter(Opcodes.ASM9, delegate, access, name, descriptor) {
                            @Override
                            protected void onMethodEnter() {
                                push("enter");
                                push(className);
                                push(name);
                                push(descriptor);
                                invokeStatic(org.objectweb.asm.Type.getType(TraceRecorder.class),
                                    new org.objectweb.asm.commons.Method("event", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"));
                            }

                            @Override
                            protected void onMethodExit(int opcode) {
                                push(opcode == ATHROW ? "throw" : "exit");
                                push(className);
                                push(name);
                                push(descriptor);
                                invokeStatic(org.objectweb.asm.Type.getType(TraceRecorder.class),
                                    new org.objectweb.asm.commons.Method("event", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"));
                            }
                        };
                    }
                };
                reader.accept(visitor, ClassReader.SKIP_FRAMES);
                return writer.toByteArray();
            } catch (Throwable error) {
                TraceRecorder.event("transform-error", className, error.getClass().getName(), "");
                return null;
            }
        }
    }
}