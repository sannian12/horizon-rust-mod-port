package dev.horizonport.trace;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;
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
    private static final int MAX_NESTED_DEPTH = 2;
    private static final int MAX_NESTED_ARCHIVES = 128;
    private static final int MAX_NESTED_ARCHIVE_BYTES = 50 * 1024 * 1024;
    private static final long MAX_TOTAL_NESTED_BYTES = 100L * 1024 * 1024;
    private static final long MAX_TOTAL_EXPANDED_BYTES = 250L * 1024 * 1024;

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
            + " classes and " + report.get("method_count").getAsInt()
            + " methods across " + report.get("archives_scanned").getAsInt() + " archive(s)");
    }

    private static JsonObject inspect(Path path) throws Exception {
        State state = new State();
        try (InputStream input = Files.newInputStream(path)) {
            scanArchive(input, path.getFileName().toString(), 0, state);
        }
        JsonObject report = new JsonObject();
        report.addProperty("archive_entries_scanned", state.entries);
        report.addProperty("archives_scanned", state.archivesScanned);
        report.addProperty("nested_archive_count", state.nestedArchives);
        report.addProperty("nested_archive_bytes", state.nestedBytes);
        report.addProperty("max_nested_depth_reached", state.maxDepth);
        report.addProperty("expanded_archive_bytes_scanned", state.expandedBytes);
        report.addProperty("class_count", state.classes.size());
        report.addProperty("method_count", state.methods.size());
        report.addProperty("method_call_edges", state.calls.size());
        report.addProperty("field_access_edges", state.fieldAccesses.size());
        report.addProperty("field_declarations", state.fieldDeclarations.size());
        report.addProperty("skipped_classes", state.skippedClasses);
        report.addProperty("class_bytes_analyzed", state.classBytes);
        report.addProperty("truncated", state.truncated);
        report.add("classes", state.classes);
        report.add("methods", state.methods);
        report.add("method_calls", state.calls);
        report.add("field_declarations", state.fieldDeclarations);
        report.add("field_accesses", state.fieldAccesses);
        report.add("parse_errors", state.errors);
        report.add("archive_errors", state.archiveErrors);
        JsonArray limitations = new JsonArray();
        limitations.add("Static JVM bytecode inventory only; it is not execution or Java compiler type resolution.");
        limitations.add("Nested JARs are scanned recursively to depth 2 under strict archive, entry, byte and class limits; deeper or oversized archives are skipped.");
        limitations.add("Multi-release classes under META-INF/versions are skipped to avoid duplicate version-specific inventories.");
        limitations.add("Dynamic dispatch, reflection, invokedynamic targets, native methods and runtime-generated classes may remain unresolved.");
        limitations.add("Method call edges describe bytecode instructions; they do not prove that a method executes.");
        limitations.add("Archive expansion limits intentionally truncate oversized or adversarial archives.");
        report.add("limitations", limitations);
        return report;
    }

    private static void scanArchive(InputStream source, String archiveName, int depth, State state) throws Exception {
        if (state.truncated) return;
        state.archivesScanned++;
        state.maxDepth = Math.max(state.maxDepth, depth);
        try (ZipInputStream zip = new ZipInputStream(source)) {
            ZipEntry entry;
            while ((entry = zip.getNextEntry()) != null) {
                state.entries++;
                if (state.entries > MAX_ENTRIES) {
                    state.truncated = true;
                    break;
                }
                if (entry.isDirectory()) continue;
                String name = entry.getName();
                if (name.startsWith("META-INF/versions/")) {
                    if (readEntry(zip, 16 * 1024 * 1024, state) == null && state.truncated) break;
                    continue;
                }
                if (name.endsWith(".class")) {
                    if (state.classes.size() >= MAX_CLASSES || state.classBytes >= MAX_TOTAL_CLASS_BYTES
                        || (entry.getSize() > MAX_CLASS_BYTES)) {
                        state.skippedClasses++;
                        if (readEntry(zip, 16 * 1024 * 1024, state) == null && state.truncated) break;
                        continue;
                    }
                    int classLimit = (int) Math.min(MAX_CLASS_BYTES, MAX_TOTAL_CLASS_BYTES - state.classBytes);
                    byte[] bytes = readEntry(zip, classLimit, state);
                    if (bytes == null) {
                        state.skippedClasses++;
                        if (state.truncated) break;
                        continue;
                    }
                    state.classBytes += bytes.length;
                    try {
                        ClassReader reader = new ClassReader(bytes);
                        ClassData visitor = new ClassData(state, archiveName + "!/" + name);
                        reader.accept(visitor, ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
                    } catch (Throwable error) {
                        JsonObject item = new JsonObject();
                        item.addProperty("archive", archiveName);
                        item.addProperty("entry", name);
                        item.addProperty("error", error.getClass().getName());
                        if (state.errors.size() < 2_000) state.errors.add(item);
                    }
                } else if (name.endsWith(".jar") && depth < MAX_NESTED_DEPTH
                    && state.nestedArchives < MAX_NESTED_ARCHIVES
                    && state.nestedBytes < MAX_TOTAL_NESTED_BYTES) {
                    int remaining = (int) Math.min(MAX_NESTED_ARCHIVE_BYTES,
                        MAX_TOTAL_NESTED_BYTES - state.nestedBytes);
                    byte[] nested = readEntry(zip, remaining, state);
                    if (nested == null) {
                        if (state.truncated) break;
                        continue;
                    }
                    state.nestedArchives++;
                    state.nestedBytes += nested.length;
                    try {
                        scanArchive(new ByteArrayInputStream(nested), archiveName + "!/" + name, depth + 1, state);
                    } catch (Exception error) {
                        JsonObject item = new JsonObject();
                        item.addProperty("archive", archiveName + "!/" + name);
                        item.addProperty("error", error.getClass().getName());
                        if (state.archiveErrors.size() < 2_000) state.archiveErrors.add(item);
                    }
                } else {
                    if (readEntry(zip, 16 * 1024 * 1024, state) == null && state.truncated) break;
                }
                if (state.truncated || state.methods.size() >= MAX_METHODS
                    || state.calls.size() >= MAX_EDGES) break;
            }
        }
    }

    private static byte[] readEntry(InputStream input, int limit, State state) throws Exception {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream(Math.min(limit, 8192));
        byte[] chunk = new byte[8192];
        int count;
        while ((count = input.read(chunk)) != -1) {
            state.expandedBytes += count;
            if (state.expandedBytes > MAX_TOTAL_EXPANDED_BYTES || buffer.size() + count > limit) {
                state.truncated = true;
                return null;
            }
            buffer.write(chunk, 0, count);
        }
        return buffer.toByteArray();
    }

    private static final class State {
        final JsonArray classes = new JsonArray();
        final JsonArray methods = new JsonArray();
        final JsonArray calls = new JsonArray();
        final JsonArray fieldDeclarations = new JsonArray();
        final JsonArray fieldAccesses = new JsonArray();
        final JsonArray errors = new JsonArray();
        final JsonArray archiveErrors = new JsonArray();
        int entries;
        int archivesScanned;
        int nestedArchives;
        int maxDepth;
        int skippedClasses;
        long nestedBytes;
        long expandedBytes;
        long classBytes;
        boolean truncated;
    }

    private static final class ClassData extends ClassVisitor {
        private final State state;
        private final String origin;
        private String owner = "";

        ClassData(State state, String origin) {
            super(Opcodes.ASM9);
            this.state = state;
            this.origin = origin;
        }

        @Override
        public void visit(int version, int access, String name, String signature, String superName, String[] interfaces) {
            owner = name;
            JsonObject item = new JsonObject();
            item.addProperty("name", name);
            item.addProperty("version", version);
            item.addProperty("access", access);
            item.addProperty("super", superName);
            item.addProperty("origin_archive_entry", origin);
            JsonArray implemented = new JsonArray();
            if (interfaces != null) for (String value : interfaces) implemented.add(value);
            item.add("interfaces", implemented);
            item.add("annotations", new JsonArray());
            state.classes.add(item);
        }

        @Override
        public AnnotationVisitor visitAnnotation(String descriptor, boolean visible) {
            JsonObject item = new JsonObject();
            item.addProperty("descriptor", descriptor);
            item.addProperty("visible", visible);
            return new AnnotationVisitor(Opcodes.ASM9) {
                @Override public void visitEnd() {
                    if (state.classes.size() > 0) state.classes.get(state.classes.size() - 1).getAsJsonObject()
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
            field.addProperty("origin_archive_entry", origin);
            if (state.fieldDeclarations.size() < MAX_EDGES) state.fieldDeclarations.add(field);
            return null;
        }

        @Override
        public MethodVisitor visitMethod(int access, String name, String descriptor, String signature, String[] exceptions) {
            if (state.methods.size() >= MAX_METHODS) {
                state.truncated = true;
                return null;
            }
            JsonObject method = new JsonObject();
            method.addProperty("owner", owner);
            method.addProperty("name", name);
            method.addProperty("descriptor", descriptor);
            method.addProperty("access", access);
            method.addProperty("origin_archive_entry", origin);
            JsonArray annotations = new JsonArray();
            method.add("annotations", annotations);
            state.methods.add(method);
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
                    edge.addProperty("origin_archive_entry", origin);
                    if (state.calls.size() < MAX_EDGES) state.calls.add(edge);
                }
                @Override public void visitFieldInsn(int opcode, String targetOwner, String fieldName, String fieldDescriptor) {
                    JsonObject edge = new JsonObject();
                    edge.addProperty("caller_owner", owner);
                    edge.addProperty("caller_method", name);
                    edge.addProperty("opcode", opcode);
                    edge.addProperty("target_owner", targetOwner);
                    edge.addProperty("field", fieldName);
                    edge.addProperty("descriptor", fieldDescriptor);
                    edge.addProperty("origin_archive_entry", origin);
                    if (state.fieldAccesses.size() < MAX_EDGES) state.fieldAccesses.add(edge);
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
                    edge.addProperty("origin_archive_entry", origin);
                    if (state.calls.size() < MAX_EDGES) state.calls.add(edge);
                }
            };
        }
    }
}
