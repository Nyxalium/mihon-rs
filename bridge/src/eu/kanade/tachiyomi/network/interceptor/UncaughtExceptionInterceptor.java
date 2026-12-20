package eu.kanade.tachiyomi.network.interceptor;

import java.io.IOException;
import okhttp3.Interceptor;
import okhttp3.Response;

public class UncaughtExceptionInterceptor implements Interceptor {
    @Override
    public Response intercept(Chain chain) throws IOException {
        try {
            return chain.proceed(chain.request());
        } catch (RuntimeException error) {
            throw error;
        }
    }
}
