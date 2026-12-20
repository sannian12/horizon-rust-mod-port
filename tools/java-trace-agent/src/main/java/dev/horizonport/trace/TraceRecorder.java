package dev.horizonport.trace;

import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.util.concurrent.atomic.AtomicLong;

public final class TraceRecorder {
    private static final AtomicLong COUNT = new AtomicLong();
    private static final long MAX_EVENTS = 250_000;
    private static BufferedWriter writer;

    private TraceRecorder() {}

    public static synchronized void configure(String arguments) {
        String output = "runtime-trace.jsonl";
        for (String part : arguments.split(";")) {
            if (part.startsWith("out=") && part.length() > 4) output = part.substring(4);
        }
        try {
            Path path = Path.of(output).toAbsolutePath();
            if (path.getParent() != null) Files.createDirectories(path.getParent());
            writer = Files.newBufferedWriter(path, StandardCharsets.UTF_8,
                StandardOpenOption.CREATE, StandardOpenOption.TRUNCATE_EXISTING, StandardOpenOption.WRITE);
            Runtime.getRuntime().addShutdownHook(new Thread(TraceRecorder::close, "horizon-trace-flush"));
        } catch (IOException error) {
            writer = null;
            System.err.println("[horizon-trace] Cannot open trace output: " + error.getMessage());
        }
    }

    public static synchronized void event(String kind, String owner, String method, String descriptor) {
        long index = COUNT.incrementAndGet();
        if (index > MAX_EVENTS || writer == null) return;
        try {
            writer.write("{\"n\":" + index
                + ",\"event\":\"" + escape(kind)
                + "\",\"class\":\"" + escape(owner)
                + "\",\"method\":\"" + escape(method)
                + "\",\"descriptor\":\"" + escape(descriptor)
                + "\",\"thread\":\"" + escape(Thread.currentThread().getName()) + "\"}");
            writer.newLine();
            if ((index & 255) == 0) writer.flush();
        } catch (IOException error) {
            System.err.println("[horizon-trace] Write failed: " + error.getMessage());
        }
    }

    public static synchronized void close() {
        if (writer == null) return;
        try { writer.flush(); writer.close(); }
        catch (IOException error) { System.err.println("[horizon-trace] Close failed: " + error.getMessage()); }
        finally { writer = null; }
    }

    private static String escape(String value) {
        return value.replace("\\", "\\\\").replace("\"", "\\\"")
            .replace("\n", "\\n").replace("\r", "\\r").replace("\t", "\\t");
    }
}