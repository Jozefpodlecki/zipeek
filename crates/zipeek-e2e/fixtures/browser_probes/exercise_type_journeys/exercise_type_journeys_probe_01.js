
            const main = document.querySelector('[data-component="main-content"]');
            const scroller = document.querySelector('[data-practice-exercise-scroll]');
            const last = document.querySelector('[data-practice-exercise="image-vocabulary"]');
            if (!main || !scroller || !last ||
                !['auto', 'scroll'].includes(getComputedStyle(scroller).overflowY) ||
                getComputedStyle(main).overflowY !== 'hidden') return false;
            const setup = document.querySelector('[data-practice-setup]');
            if (!setup || setup.getBoundingClientRect().bottom > innerHeight + 2 ||
                main.scrollHeight > main.clientHeight + 2) return false;
            const needsScroll = scroller.scrollHeight > scroller.clientHeight;
            scroller.scrollTop = scroller.scrollHeight;
            const boundary = scroller.getBoundingClientRect();
            const tile = last.getBoundingClientRect();
            return (!needsScroll || scroller.scrollTop > 0) &&
                tile.bottom <= boundary.bottom + 2 && tile.top >= boundary.top - 2 &&
                main.scrollTop === 0;
            