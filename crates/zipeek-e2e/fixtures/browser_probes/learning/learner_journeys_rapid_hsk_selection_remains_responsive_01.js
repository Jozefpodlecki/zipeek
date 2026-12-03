
for (const id of ['3:2', '3:3', '3:4', '3:5', '3:2', '3:3']) {
    const band = document.querySelector(`[data-hsk-band='${id}']`);
    if (!band) throw new Error(`Missing HSK filter button: ${id}`);
    band.click();
}
