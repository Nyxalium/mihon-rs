package eu.kanade.tachiyomi.network;

public class HttpException extends RuntimeException {
    public final int code;

    public HttpException(int code) {
        super("HTTP error " + code);
        this.code = code;
    }
}
