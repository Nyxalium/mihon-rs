package eu.kanade.tachiyomi.source.model;

import kotlin.jvm.internal.DefaultConstructorMarker;
import kotlinx.serialization.json.JsonObject;
import java.io.Serializable;
import java.util.List;
import java.util.Map;

public interface SManga extends Serializable {
    int UNKNOWN = 0;
    int ONGOING = 1;
    int COMPLETED = 2;
    int LICENSED = 3;
    int PUBLISHING_FINISHED = 4;
    int CANCELLED = 5;
    int ON_HIATUS = 6;
    int DROPPED = 7;
    int UPCOMING = 8;

    String getUrl();

    void setUrl(String url);

    String getTitle();

    void setTitle(String title);

    List<String> getAltTitles();

    void setAltTitles(List<String> altTitles);

    String getThumbnail_url();

    void setThumbnail_url(String thumbnailUrl);

    String getBanner();

    void setBanner(String banner);

    String getArtist();

    void setArtist(String artist);

    String getAuthor();

    void setAuthor(String author);

    int getStatus();

    void setStatus(int status);

    String getDescription();

    void setDescription(String description);

    String getGenre();

    void setGenre(String genre);

    List<String> getGenres();

    void setGenres(List<String> genres);

    boolean getInitialized();

    void setInitialized(boolean initialized);

    JsonObject getMemo();

    void setMemo(JsonObject memo);

    ContentRating getContentRating();

    void setContentRating(ContentRating contentRating);

    ReadingMode getReadingMode();

    void setReadingMode(ReadingMode readingMode);

    Map<Tracker, String> getTrackers();

    void setTrackers(Map<Tracker, String> trackers);

    UpdateStrategy getUpdate_strategy();

    void setUpdate_strategy(UpdateStrategy updateStrategy);

    String getLanguage();

    void setLanguage(String language);

    String getOriginalLanguage();

    void setOriginalLanguage(String originalLanguage);

    Rating getRating();

    void setRating(Rating rating);

    List<ExternalLink> getExternalLinks();

    void setExternalLinks(List<ExternalLink> externalLinks);

    List<ExtraInfo> getExtraInfo();

    void setExtraInfo(List<ExtraInfo> extraInfo);

    Stats getStats();

    void setStats(Stats stats);

    Companion Companion = new Companion();

    final class Companion {
        Companion() {
        }

        public SManga create() {
            return new SMangaImpl();
        }
    }

    final class Rating {
        private final int score;
        private final Integer votes;

        public Rating(int score) {
            this(score, null);
        }

        public Rating(int score, Integer votes) {
            this.score = score;
            this.votes = votes;
        }

        public Rating(int score, Integer votes, int mask, DefaultConstructorMarker marker) {
            this(score, (mask & 2) != 0 ? null : votes);
        }

        public int getScore() {
            return score;
        }

        public Integer getVotes() {
            return votes;
        }
    }

    final class ExternalLink {
        private final String label;
        private final String url;
        private final String language;

        public ExternalLink(String label, String url) {
            this(label, url, null);
        }

        public ExternalLink(String label, String url, String language) {
            this.label = label;
            this.url = url;
            this.language = language;
        }

        public ExternalLink(String label, String url, String language, int mask, DefaultConstructorMarker marker) {
            this(label, url, (mask & 4) != 0 ? null : language);
        }

        public String getLabel() {
            return label;
        }

        public String getUrl() {
            return url;
        }

        public String getLanguage() {
            return language;
        }
    }

    final class ExtraInfo {
        private final String label;
        private final String value;

        public ExtraInfo(String label, String value) {
            this.label = label;
            this.value = value;
        }

        public String getLabel() {
            return label;
        }

        public String getValue() {
            return value;
        }
    }

    final class Stats {
        private final Long views;
        private final Long likes;
        private final Long followers;

        public Stats() {
            this(null, null, null);
        }

        public Stats(Long views, Long likes, Long followers) {
            this.views = views;
            this.likes = likes;
            this.followers = followers;
        }

        public Stats(Long views, Long likes, Long followers, int mask, DefaultConstructorMarker marker) {
            this(
                    (mask & 1) != 0 ? null : views,
                    (mask & 2) != 0 ? null : likes,
                    (mask & 4) != 0 ? null : followers);
        }

        public Long getViews() {
            return views;
        }

        public Long getLikes() {
            return likes;
        }

        public Long getFollowers() {
            return followers;
        }
    }

    enum ContentRating {
        Everyone,
        Teen,
        Mature,
        Adults
    }

    enum ReadingMode {
        RightToLeft,
        LeftToRight,
        LongStrip
    }

    enum Tracker {
        AniList,
        Bangumi,
        Comick,
        Hikka,
        Kitsu,
        MangaBaka,
        MangaUpdates,
        MyAnimeList,
        Shikimori,
        AnimePlanet,
        NovelUpdates
    }
}
