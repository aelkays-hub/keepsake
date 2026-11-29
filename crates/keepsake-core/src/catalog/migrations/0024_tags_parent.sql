-- Keepsake catalog schema v24: an index on a tag's parent.
--
-- Finding a tag's children (the tag tree, removing unused tags, the
-- ON DELETE CASCADE from a parent) scanned the whole tags table for each
-- tag. With thousands of tags (aircraft reads add one per airline, type
-- and registration) every keyword edit paid for it.

CREATE INDEX tags_parent ON tags(parent_id);
