-- P5: preserve the difference between an unset BOM operation rate and an
-- explicit zero (a legitimately free operation).
--
-- `hour_rate` was NOT NULL DEFAULT 0, so the loader could not tell "operator
-- left the rate empty" (fall back to the workstation rate) from "operator set
-- the operation to 0" (free). Dropping the default/not-null lets an omitted
-- field persist as NULL while an explicit 0 stays 0.
ALTER TABLE "doc_bom_operation" ALTER COLUMN "hour_rate" DROP NOT NULL;
ALTER TABLE "doc_bom_operation" ALTER COLUMN "hour_rate" DROP DEFAULT;

-- Legacy rows with 0 were always treated as unset before this migration;
-- keep that behavior. New explicit zeros are written after this point.
UPDATE "doc_bom_operation" SET "hour_rate" = NULL WHERE "hour_rate" = 0;
