const originalExamplePost = Worker.prototype.postMessage;
window.exampleProbe = {count: 3, queries: 0};
Worker.prototype.postMessage = function (message, ...rest) {
    if (message.type === 'CREATE_PREPARED' && typeof message.data?.[1] === 'string' && message.data[1].includes('FROM entry_example_sentences a')) {
        exampleProbe.queries++;
        const sql = `SELECT sentence_id, chinese, traditional, english, pinyin, sense_context
            FROM (VALUES
                (1, '这个样子很好。', '這個樣子很好。', 'This looks good.', 'zhe4 ge5 yang4 zi5 hen3 hao3', '1, 2'),
                (2, '样子变了。', '樣子變了。', 'Its appearance has changed.', 'yang4 zi5 bian4 le5', NULL),
                (3, '他照样工作。', '他照樣工作。', 'He works as usual.', 'ta1 zhao4 yang4 gong1 zuo4', '2')
            ) AS examples(sentence_id, chinese, traditional, english, pinyin, sense_context)
            WHERE ? = 26 AND sentence_id <= ${Math.max(0, Math.min(3, exampleProbe.count))}
            ORDER BY sentence_id`;
        message = {...message, data: [message.data[0], sql]};
    }
    return originalExamplePost.call(this, message, ...rest);
};
window.finishExampleProbe = () => { Worker.prototype.postMessage = originalExamplePost; };
