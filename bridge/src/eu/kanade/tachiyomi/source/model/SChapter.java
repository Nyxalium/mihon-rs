package eu.kanade.tachiyomi.source.model;

import kotlin.jvm.internal.DefaultConstructorMarker;
import kotlin.time.Instant;
import kotlinx.serialization.json.JsonObject;
import java.io.Serializable;
import java.util.List;

public interface SChapter extends Serializable {
    String getUrl();

    void setUrl(String url);

    String getName();

    void setName(String name);

    Thumbnail getThumbnail();

    void setThumbnail(Thumbnail thumbnail);

    String getVolume();

    void setVolume(String volume);

    float getChapter_number();

    void setChapter_number(float chapterNumber);

    String getNumber();

    void setNumber(String number);

    String getScanlator();

    void setScanlator(String scanlator);

    List<String> getScanlators();

    void setScanlators(List<String> scanlators);

    long getDate_upload();

    void setDate_upload(long dateUpload);

    String getLanguage();

    void setLanguage(String language);

    ContentAccess getContentAccess();

    void setContentAccess(ContentAccess contentAccess);

    String getNote();

    void setNote(String note);

    Stats getStats();

    void setStats(Stats stats);

    boolean getHasMusic();

    void setHasMusic(boolean hasMusic);

    JsonObject getMemo();

    void setMemo(JsonObject memo);

    Companion Companion = new Companion();

    final class Companion {
        Companion() {
        }

        public SChapter create() {
            return new SChapterImpl();
        }
    }

    final class Thumbnail {
        private final String url;
        private final double aspectRatio;

        public Thumbnail(String url) {
            this(url, 1.0);
        }

        public Thumbnail(String url, double aspectRatio) {
            this.url = url;
            this.aspectRatio = aspectRatio;
        }

        public Thumbnail(String url, double aspectRatio, int mask, DefaultConstructorMarker marker) {
            this(url, (mask & 2) != 0 ? 1.0 : aspectRatio);
        }

        public String getUrl() {
            return url;
        }

        public double getAspectRatio() {
            return aspectRatio;
        }
    }

    final class Stats {
        private final Long views;
        private final Long likes;

        public Stats() {
            this(null, null);
        }

        public Stats(Long views, Long likes) {
            this.views = views;
            this.likes = likes;
        }

        public Stats(Long views, Long likes, int mask, DefaultConstructorMarker marker) {
            this((mask & 1) != 0 ? null : views, (mask & 2) != 0 ? null : likes);
        }

        public Long getViews() {
            return views;
        }

        public Long getLikes() {
            return likes;
        }
    }

    interface ContentAccess {
        final class Open implements ContentAccess {
            public static final Open INSTANCE = new Open();

            private Open() {
            }
        }

        final class Unlocked implements ContentAccess {
            public static final Unlocked INSTANCE = new Unlocked();

            private Unlocked() {
            }
        }

        final class Locked implements ContentAccess {
            public static final Locked INSTANCE = new Locked();

            private Locked() {
            }
        }

        final class Scheduled implements ContentAccess {
            private final Instant unlockAt;

            public Scheduled(Instant unlockAt) {
                this.unlockAt = unlockAt;
            }

            public Instant getUnlockAt() {
                return unlockAt;
            }
        }
    }
}
