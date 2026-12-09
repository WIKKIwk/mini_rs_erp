CREATE TRIGGER mini_order_page_change
AFTER INSERT OR UPDATE OR DELETE ON mini_order_document_numbers
FOR EACH ROW EXECUTE FUNCTION public.mini_tick_order_page('notify');

CREATE TRIGGER mini_order_page_truncate
AFTER TRUNCATE ON mini_order_document_numbers
FOR EACH STATEMENT EXECUTE FUNCTION public.mini_tick_order_page('notify');
