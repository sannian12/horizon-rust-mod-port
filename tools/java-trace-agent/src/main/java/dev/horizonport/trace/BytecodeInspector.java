package dev.horizonport.trace;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Enumeration;
import java.util.jar.JarEntry;
import java.util.jar.JarFile;
import org.objectweb.asm.AnnotationVisitor;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.FieldVisitor;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

public final class BytecodeInspector {
    private static final int MAX_ENTRIES = 100_000;
    private static final int MAX_CLASSES = 20_000;
    private static final int MAX_CLASS_BYTES = 2 * 1024 * 1024;
    private static final long MAX_TOTAL_CLASS_BYTES = 100L * 1024 * 1024;
    private static final int MAX_METHODS = 250_000;
    private static final int MAX_EDGES = 500_000;

    private BytecodeInspector() {}

    public static void main(String[] args) throws Exception {
        if (args.length != 2) {
            System.err.println("Usage: BytecodeInspector <mod.jar> <output.json>");
            System.exit(2);
        }
        JsonObject report = inspect(Path.of(args[0]));
        Path output = Path.of(args[1]);
        if (output.getParent() != null) Files.createDirectories(output.getParent());
        Gson gson = new GsonBuilder().setPrettyPrinting().create();
        Files.writeString(output, gson.toJson(report));
        System.out.println("Inspected " + report.get("class_count").getAsInt()
            + " classes and " + report.get("method_count").getAsInt() + " methods");
    }

    private static JsonObject inspect(Path path) throws Exception {
        JsonArray classes = new JsonArray();
        JsonArray methods = new JsonArray();
        JsonArray calls = new JsonArray();
        JsonArray fieldDeclarations = new JsonArray();
        JsonArray fieldAccesses = new JsonArray();
        JsonArray errors = new JsonArray();
        int entries = 0;
        int skipped = 0;
        long totalBytes = 0;
        try (JarFile jar = new JarFile(path.toFile())) {
            Enumeration<JarEntry> enumeration = jar.entries();
            while (enumeration.hasMoreElements()) {
                JarEntry entry = enumeration.nextElement();
                entries++;
                if (entries > MAX_ENTRIES) throw new IllegalArgumentException("Archive entry safety limit exceeded");
                String name = entry.getName();
                if (entry.isDirectory() || !name.endsWith(".class") || name.startsWith("META-INF/versions/")) continue;
                if (classes.size() >= MAX_CLASSES || entry.getSize() > MAX_CLASS_BYTES
                    || (entry.getSize() >= 0 && totalBytes + entry.getSize() > MAX_TOTAL_CLASS_BYTES)) {
                    skipped++;
                    continue;
                }
                byte[] bytes;
                boolean oversized = false;
                try (InputStream input = jar.getInputStream(entry);
                     ByteArrayOutputStream buffer = new ByteArrayOutputStream()) {
                    byte[] chunk = new byte[8192];
                    int count;
                    while ((count = input.read(chunk)) != -1) {
                        if (buffer.size() + count > MAX_CLASS_BYTES) {
                            oversized = true;
                            break;
                        }
                        buffer.write(chunk, 0, count);
                    }
                    bytes = buffer.toByteArray();
                }
                if (oversized) {
                    skipped++;
                    continue;
                }
                totalBytes += bytes.length;
                try {
                    ClassReader reader = new ClassReader(bytes);
                    ClassData visitor = new ClassData(classes, methods, calls, fieldDeclarations, fieldAccesses);
                    reader.accept(visitor, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
                } catch (Throwable error) {
                    JsonObject item = new JsonObject();
                    item.addProperty("entry", name);
                    item.addProperty("error", error.getClass().getName());
                    if (errors.size() < 2_000) errors.add(item);
                }
                if (methods.size() >= MAX_METHODS || calls.size() >= MAX_EDGES) break;
            }
        }
        JsonObject report = new JsonObject();
        report.addProperty("archive_entries_scanned", entries);
        report.addProperty("class_count", classes.size());
        report.addProperty("method_count", methods.size());
        report.addProperty("method_call_edges", calls.size());
        report.addProperty("field_access_edges", fieldAccesses.size());
        report.addProperty("field_declarations", fieldDeclarations.size());
        report.addProperty("skipped_classes", skipped);
        report.addProperty("class_bytes_analyzed", totalBytes);
        report.add("classes", classes);
        report.add("methods", methods);
        report.add("method_calls", calls);
        report.add("field_declarations", fieldDeclarations);
        report.add("field_accesses", fieldAccesses);
        report.add("parse_errors", errors);
        JsonArray limitations = new JsonArray();
        limitations.add("This is static JVM bytecode inventory, not execution or Java compiler type resolution.");
        limitations.add("Dynamic dispatch, reflection, invokedynamic targets, native methods and runtime-generated classes may remain unresolved.");
        limitations.add("Method call edges describe bytecode instructions; they do not prove that a method executes.");
        limitations.add("Class and byte limits intentionally truncate oversized archives.");
        report.add("limitations", limitations);
        return report;
    }

    private static final class ClassData extends ClassVisitor {
        private final JsonArray classes;
        private final JsonArray methods;
        private final JsonArray calls;
        private final JsonArray fieldDeclarations;
        private final JsonArray fieldAccesses;
        private String owner = "";

        ClassData(JsonArray classes, JsonArray methods, JsonArray calls, JsonArray fieldDeclarations, JsonArray fieldAccesses) {
            super(Opcodes.ASM9);
            this.classes = classes;
            this.methods = methods;
            this.calls = calls;
            this.fieldDeclarations = fieldDeclarations;
            this.fieldAccesses = fieldAccesses;
        }

        @Override
        public void visit(int version, int access, String name, String signature, String superName, String[] interfaces) {
            owner = name;
            JsonObject item = new JsonObject();
            item.addProperty("name", name);
            item.addProperty("version", version);
            item.addProperty("access", access);
            item.addProperty("super", superName);
            JsonArray implemented = new JsonArray();
            if (interfaces != null) for (String value : interfaces) implemented.add(value);
            item.add("interfaces", implemented);
            item.add("annotations", new JsonArray());
            classes.add(item);
        }

        @Override
        public AnnotationVisitor visitAnnotation(String descriptor, boolean visible) {
            JsonObject item = new JsonObject();
            item.addProperty("descriptor", descriptor);
            item.addProperty("visible", visible);
            return new AnnotationVisitor(Opcodes.ASM9) {
                @Override public void visitEnd() {
                    if (classes.size() > 0) classes.get(classes.size() - 1).getAsJsonObject()
                        .getAsJsonArray("annotations").add(item);
                }
            };
        }

        @Override
        public FieldVisitor visitField(int access, String name, String descriptor, String signature, Object value) {
            JsonObject field = new JsonObject();
            field.addProperty("owner", owner);
            field.addProperty("name", name);
            field.addProperty("descriptor", descriptor);
            field.addProperty("access", access);
            if (fieldDeclarations.size() < MAX_EDGES) fieldDeclarations.add(field);
            return null;
        }

        @Override
        public MethodVisitor visitMethod(int access, String name, String descriptor, String signature, String[] exceptions) {
            JsonObject method = new JsonObject();
            method.addProperty("owner", owner);
            method.addProperty("name", name);
            method.addProperty("descriptor", descriptor);
            method.addProperty("access", access);
            JsonArray annotations = new JsonArray();
            method.add("annotations", annotations);
            methods.add(method);
            return new MethodVisitor(Opcodes.ASM9) {
                @Override public AnnotationVisitor visitAnnotation(String annotation, boolean visible) {
                    annotations.add(annotation);
                    return null;
                }
                @Override public void visitMethodInsn(int opcode, String targetOwner, String targetName, String targetDescriptor, boolean isInterface) {
                    JsonObject edge = new JsonObject();
                    edge.addProperty("caller_owner", owner);
                    edge.addProperty("caller_method", name);
                    edge.addProperty("caller_descriptor", descriptor);
                    edge.addProperty("opcode", opcode);
                    edge.addProperty("target_owner", targetOwner);
                    edge.addProperty("target_method", targetName);
                    edge.addProperty("target_descriptor", targetDescriptor);
                    edge.addProperty("interface_call", isInterface);
                    if (calls.size() < MAX_EDGES) calls.add(edge);
                }
                @Override public void visitFieldInsn(int opcode, String targetOwner, String fieldName, String fieldDescriptor) {
                    JsonObject edge = new JsonObject();
                    edge.addProperty("caller_owner", owner);
                    edge.addProperty("caller_method", name);
                    edge.addProperty("opcode", opcode);
                    edge.addProperty("target_owner", targetOwner);
                    edge.addProperty("field", fieldName);
                    edge.addProperty("descriptor", fieldDescriptor);
                    if (fieldAccesses.size() < MAX_EDGES) fieldAccesses.add(edge);
                }
                @Override public void visitInvokeDynamicInsn(String dynamicName, String dynamicDescriptor, org.objectweb.asm.Handle bootstrap, Object... arguments) {
                    JsonObject edge = new JsonObject();
                    edge.addProperty("caller_owner", owner);
                    edge.addProperty("caller_method", name);
                    edge.addProperty("kind", "invokedynamic");
                    edge.addProperty("dynamic_name", dynamicName);
                    edge.addProperty("dynamic_descriptor", dynamicDescriptor);
                    edge.addProperty("bootstrap_owner", bootstrap.getOwner());
                    edge.addProperty("bootstrap_method", bootstrap.getName());
                    edge.addProperty("bootstrap_descriptor", bootstrap.getDesc());
                    if (calls.size() < MAX_EDGES) calls.add(edge);
                }
            };
        }
    }
}
