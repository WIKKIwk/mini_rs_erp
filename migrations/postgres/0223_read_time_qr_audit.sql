-- Duplicate-QR findings are now refreshed from the audit's own batch snapshot.
-- Remove only the derived counts and expression index introduced by 0222.
DROP TRIGGER mini_audit_qr_change ON public.mini_progress_batches;
DROP TRIGGER mini_audit_qr_reset ON public.mini_progress_batches;
DROP INDEX public.mini_batch_audit_qr;
DROP TABLE public.mini_audit_qr_groups;
DROP FUNCTION public.mini_update_audit_qr_groups();
DROP FUNCTION public.mini_audit_qr_key(text);
