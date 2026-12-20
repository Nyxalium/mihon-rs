package eu.kanade.tachiyomi.source.model;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import kotlinx.serialization.json.JsonObject;

public class SMangaImpl implements SManga {
    private String url = "";
    private String title = "";
    private List<String> altTitles = Collections.emptyList();
    private String thumbnailUrl;
    private String banner;
    private String artist;
    private String author;
    private int status;
    private String language;
    private String originalLanguage;
    private SManga.ContentRating contentRating;
    private SManga.Rating rating;
    private String description;
    private List<String> genres = Collections.emptyList();
    private List<SManga.ExternalLink> externalLinks = Collections.emptyList();
    private List<SManga.ExtraInfo> extraInfo = Collections.emptyList();
    private Map<SManga.Tracker, String> trackers = Collections.emptyMap();
    private SManga.Stats stats = new SManga.Stats();
    private SManga.ReadingMode readingMode;
    private UpdateStrategy updateStrategy = UpdateStrategy.ALWAYS_UPDATE;
    private boolean initialized;
    private JsonObject memo = new JsonObject(new LinkedHashMap<>());

    public SMangaImpl() {
    }

    @Override
    public String getUrl() {
        return url;
    }

    @Override
    public void setUrl(String url) {
        this.url = url;
    }

    @Override
    public String getTitle() {
        return title;
    }

    @Override
    public void setTitle(String title) {
        this.title = title;
    }

    @Override
    public List<String> getAltTitles() {
        return altTitles;
    }

    @Override
    public void setAltTitles(List<String> altTitles) {
        this.altTitles = altTitles == null ? Collections.emptyList() : altTitles;
    }

    @Override
    public String getThumbnail_url() {
        return thumbnailUrl;
    }

    @Override
    public void setThumbnail_url(String thumbnailUrl) {
        this.thumbnailUrl = thumbnailUrl;
    }

    @Override
    public String getBanner() {
        return banner;
    }

    @Override
    public void setBanner(String banner) {
        this.banner = banner;
    }

    @Override
    public String getArtist() {
        return artist;
    }

    @Override
    public void setArtist(String artist) {
        this.artist = artist;
    }

    @Override
    public String getAuthor() {
        return author;
    }

    @Override
    public void setAuthor(String author) {
        this.author = author;
    }

    @Override
    public int getStatus() {
        return status;
    }

    @Override
    public void setStatus(int status) {
        this.status = status;
    }

    @Override
    public String getDescription() {
        return description;
    }

    @Override
    public void setDescription(String description) {
        this.description = description;
    }

    @Override
    public String getGenre() {
        if (genres == null || genres.isEmpty()) {
            return null;
        }
        return String.join(", ", genres);
    }

    @Override
    public void setGenre(String genre) {
        if (genre == null) {
            genres = Collections.emptyList();
            return;
        }
        List<String> list = new ArrayList<>();
        for (String part : genre.split(", ")) {
            String trimmed = part.trim();
            if (!trimmed.isEmpty() && !list.contains(trimmed)) {
                list.add(trimmed);
            }
        }
        genres = list;
    }

    @Override
    public List<String> getGenres() {
        return genres;
    }

    @Override
    public void setGenres(List<String> genres) {
        this.genres = genres == null ? Collections.emptyList() : genres;
    }

    @Override
    public boolean getInitialized() {
        return initialized;
    }

    @Override
    public void setInitialized(boolean initialized) {
        this.initialized = initialized;
    }

    @Override
    public JsonObject getMemo() {
        return memo;
    }

    @Override
    public void setMemo(JsonObject memo) {
        this.memo = memo;
    }

    @Override
    public SManga.ContentRating getContentRating() {
        return contentRating;
    }

    @Override
    public void setContentRating(SManga.ContentRating contentRating) {
        this.contentRating = contentRating;
    }

    @Override
    public SManga.ReadingMode getReadingMode() {
        return readingMode;
    }

    @Override
    public void setReadingMode(SManga.ReadingMode readingMode) {
        this.readingMode = readingMode;
    }

    @Override
    public Map<SManga.Tracker, String> getTrackers() {
        return trackers;
    }

    @Override
    public void setTrackers(Map<SManga.Tracker, String> trackers) {
        this.trackers = trackers == null ? Collections.emptyMap() : trackers;
    }

    @Override
    public UpdateStrategy getUpdate_strategy() {
        return updateStrategy;
    }

    @Override
    public void setUpdate_strategy(UpdateStrategy updateStrategy) {
        this.updateStrategy = updateStrategy;
    }

    @Override
    public String getLanguage() {
        return language;
    }

    @Override
    public void setLanguage(String language) {
        this.language = language;
    }

    @Override
    public String getOriginalLanguage() {
        return originalLanguage;
    }

    @Override
    public void setOriginalLanguage(String originalLanguage) {
        this.originalLanguage = originalLanguage;
    }

    @Override
    public SManga.Rating getRating() {
        return rating;
    }

    @Override
    public void setRating(SManga.Rating rating) {
        this.rating = rating;
    }

    @Override
    public List<SManga.ExternalLink> getExternalLinks() {
        return externalLinks;
    }

    @Override
    public void setExternalLinks(List<SManga.ExternalLink> externalLinks) {
        this.externalLinks = externalLinks == null ? Collections.emptyList() : externalLinks;
    }

    @Override
    public List<SManga.ExtraInfo> getExtraInfo() {
        return extraInfo;
    }

    @Override
    public void setExtraInfo(List<SManga.ExtraInfo> extraInfo) {
        this.extraInfo = extraInfo == null ? Collections.emptyList() : extraInfo;
    }

    @Override
    public SManga.Stats getStats() {
        return stats;
    }

    @Override
    public void setStats(SManga.Stats stats) {
        this.stats = stats;
    }

    @Override
    public String toString() {
        return "SMangaImpl(url=" + url + ", title=" + title + ")";
    }
}
