package eu.kanade.tachiyomi.source.model;

import android.net.Uri;
import eu.kanade.tachiyomi.network.ProgressListener;
import kotlin.jvm.internal.DefaultConstructorMarker;

public class Page implements ProgressListener {
    private String url;
    private String imageUrl;
    private String musicKey;
    private Integer legacyIndex;
    private Uri uri;
    private volatile int progress;

    public Page() {
        this("", null, (String) null);
    }

    public Page(String url, String imageUrl, String musicKey) {
        this.url = url;
        this.imageUrl = imageUrl;
        this.musicKey = musicKey;
    }

    public Page(String url, String imageUrl, String musicKey, int mask, DefaultConstructorMarker marker) {
        this(
                (mask & 1) != 0 ? "" : url,
                (mask & 2) != 0 ? null : imageUrl,
                (mask & 4) != 0 ? null : musicKey);
    }

    public Page(int index, String url, String imageUrl, String musicKey) {
        this(url, imageUrl, musicKey);
        this.legacyIndex = Integer.valueOf(index);
    }

    public Page(int index, String url, String imageUrl, Uri uri) {
        this(url, imageUrl, (String) null);
        this.legacyIndex = Integer.valueOf(index);
        this.uri = uri;
    }

    public Page(int index, String url, String imageUrl, Uri uri, int mask, DefaultConstructorMarker marker) {
        this(
                index,
                (mask & 2) != 0 ? "" : url,
                (mask & 4) != 0 ? null : imageUrl,
                (mask & 8) != 0 ? null : uri);
    }

    public Page(int index) {
        this(index, "", null, (Uri) null);
    }

    public String getUrl() {
        return url;
    }

    public String getImageUrl() {
        return imageUrl;
    }

    public void setImageUrl(String imageUrl) {
        this.imageUrl = imageUrl;
    }

    public String getMusicKey() {
        return musicKey;
    }

    public void setMusicKey(String musicKey) {
        this.musicKey = musicKey;
    }

    public int getIndex() {
        return legacyIndex == null ? 0 : legacyIndex.intValue();
    }

    public Uri getUri() {
        return uri;
    }

    public void setUri(Uri uri) {
        this.uri = uri;
    }

    public int getProgress() {
        return progress;
    }

    public void setProgress(int progress) {
        this.progress = progress;
    }

    @Override
    public void update(long bytesRead, long contentLength, boolean done) {
        progress = contentLength > 0 ? (int) (100 * bytesRead / contentLength) : -1;
    }
}
