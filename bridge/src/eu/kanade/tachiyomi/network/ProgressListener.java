package eu.kanade.tachiyomi.network;

public interface ProgressListener {
    void update(long bytesRead, long contentLength, boolean done);
}
