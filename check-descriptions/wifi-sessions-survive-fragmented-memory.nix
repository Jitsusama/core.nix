''
  the XPS 14's kernel lets Wi-Fi's block-ack reorder buffers come from vmalloc when memory is
  too fragmented for an order-5 block, and frees them nowhere with kfree() or kfree_sensitive()
''
