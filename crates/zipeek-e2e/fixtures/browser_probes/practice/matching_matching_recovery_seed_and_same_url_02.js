
const post = Worker.prototype.postMessage;
Worker.prototype.postMessage = function(message, ...rest) {
    if (message.type === 'CREATE_PREPARED' &&
        message.data[1].includes('SELECT * FROM lexical_entry_proficiency_projection WHERE hsk3_level BETWEEN')) {
        message = {
            ...message,
            data: [
                message.data[0],
                message.data[1].replace(' ORDER BY id ASC', ' AND FALSE ORDER BY id ASC')
            ]
        };
    }
    return post.call(this, message, ...rest);
};
location.hash='#/practice/eng-pinyin?offset=8';
