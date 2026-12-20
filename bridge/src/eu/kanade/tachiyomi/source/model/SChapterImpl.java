package eu.kanade.tachiyomi.source.model;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import kotlinx.serialization.json.JsonObject;

public class SChapterImpl implements SChapter {
    private String url = "";
    private String name = "";
    private SChapter.Thumbnail thumbnail;
    private String volume = "nan";
    private String number = "nan";
    private List<String> scanlators = Collections.emptyList();
    private long dateUpload;
    private String language;
    private SChapter.ContentAccess contentAccess = SChapter.ContentAccess.Open.INSTANCE;
    private String note;
    private SChapter.Stats stats = new SChapter.Stats();
    private boolean hasMusic;
    private JsonObject memo = new JsonObject(new LinkedHashMap<>());

    public SChapterImpl() {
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
    public String getName() {
        return name;
    }

    @Override
    public void setName(String name) {
        this.name = name;
    }

    @Override
    public SChapter.Thumbnail getThumbnail() {
        return thumbnail;
    }

    @Override
    public void setThumbnail(SChapter.Thumbnail thumbnail) {
        this.thumbnail = thumbnail;
    }

    @Override
    public String getVolume() {
        return volume;
    }

    @Override
    public void setVolume(String volume) {
        this.volume = volume;
    }

    @Override
    public float getChapter_number() {
        String numberString = number;
        if (numberString == null || numberString.isEmpty()) {
            return -1f;
        }
        char last = numberString.charAt(numberString.length() - 1);
        Character letter = Character.isLetter(last) ? Character.valueOf(last) : null;
        String numeric = letter == null ? numberString : numberString.substring(0, numberString.length() - 1);
        float value;
        try {
            value = Float.parseFloat(numeric);
        } catch (NumberFormatException e) {
            return -1f;
        }
        if (letter != null) {
            int tenths = letter.charValue() - 'a' + 1;
            if (tenths < 10 && numberString.indexOf('.') < 0) {
                return value + tenths / 10f;
            }
        }
        return value;
    }

    @Override
    public void setChapter_number(float value) {
        boolean known = Float.isFinite(value) && (value > -1f || value == -2f);
        if (!known) {
            number = "nan";
            return;
        }
        String plain = new BigDecimal(Float.toString(value))
                .setScale(3, RoundingMode.HALF_EVEN)
                .stripTrailingZeros()
                .toPlainString();
        number = plain;
    }

    @Override
    public String getNumber() {
        return number;
    }

    @Override
    public void setNumber(String number) {
        this.number = number;
    }

    @Override
    public String getScanlator() {
        if (scanlators == null || scanlators.isEmpty()) {
            return null;
        }
        return String.join(", ", scanlators);
    }

    @Override
    public void setScanlator(String value) {
        if (value == null) {
            scanlators = Collections.emptyList();
            return;
        }
        String trimmed = value.trim();
        if (trimmed.isEmpty()) {
            scanlators = Collections.emptyList();
        } else {
            List<String> list = new ArrayList<>();
            list.add(trimmed);
            scanlators = list;
        }
    }

    @Override
    public List<String> getScanlators() {
        return scanlators;
    }

    @Override
    public void setScanlators(List<String> scanlators) {
        this.scanlators = scanlators == null ? Collections.emptyList() : scanlators;
    }

    @Override
    public long getDate_upload() {
        return dateUpload;
    }

    @Override
    public void setDate_upload(long dateUpload) {
        this.dateUpload = dateUpload;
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
    public SChapter.ContentAccess getContentAccess() {
        return contentAccess;
    }

    @Override
    public void setContentAccess(SChapter.ContentAccess contentAccess) {
        this.contentAccess = contentAccess;
    }

    @Override
    public String getNote() {
        return note;
    }

    @Override
    public void setNote(String note) {
        this.note = note;
    }

    @Override
    public SChapter.Stats getStats() {
        return stats;
    }

    @Override
    public void setStats(SChapter.Stats stats) {
        this.stats = stats;
    }

    @Override
    public boolean getHasMusic() {
        return hasMusic;
    }

    @Override
    public void setHasMusic(boolean hasMusic) {
        this.hasMusic = hasMusic;
    }

    @Override
    public JsonObject getMemo() {
        return memo;
    }

    @Override
    public void setMemo(JsonObject memo) {
        this.memo = memo;
    }
}
