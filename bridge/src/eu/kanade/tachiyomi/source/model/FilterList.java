package eu.kanade.tachiyomi.source.model;

import java.util.AbstractList;
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.RandomAccess;

public class FilterList extends AbstractList<Filter> implements RandomAccess {
    private final List<Filter> list;

    public FilterList(List<Filter> list) {
        this.list = list;
    }

    public FilterList(Filter... fs) {
        this.list = fs != null && fs.length > 0 ? Arrays.asList(fs) : Collections.emptyList();
    }

    public List<Filter> getList() {
        return list;
    }

    @Override
    public Filter get(int index) {
        return list.get(index);
    }

    @Override
    public int size() {
        return list.size();
    }

    @Override
    public boolean equals(Object other) {
        return false;
    }

    @Override
    public int hashCode() {
        return list.hashCode();
    }
}
